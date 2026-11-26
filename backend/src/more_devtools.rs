use crate::api::{ApiError, Config, Result, normalize_hex};
use crate::inspector::Inspector;
use alloy_primitives::{U256, hex};
use alloy_rlp::{Decodable, Header};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

mod export;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/tools/balance", get(balance))
        .route("/api/tools/export", get(export::download))
        .route("/api/tools/broadcast", post(broadcast))
        .layer(DefaultBodyLimit::max(300_000))
}

static SLOTS: Semaphore = Semaphore::const_new(6);

async fn rpc(node: &Inspector, method: &str, args: Value) -> Result<Value> {
    let response = node.rpc_response(method, args).await?;
    response
        .get("result")
        .filter(|v| !v.is_null())
        .cloned()
        .ok_or(ApiError::RpcUnavailable)
}

fn quantity(value: &Value) -> Result<i64> {
    value
        .as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .and_then(|s| i64::from_str_radix(s, 16).ok())
        .filter(|n| *n >= 0)
        .ok_or(ApiError::RpcUnavailable)
}

// Bind the configured endpoint to the explorer's current indexed fork, including
// networks that reuse a chain ID and genesis after a reset.
async fn network(cfg: &Config) -> Result<&Inspector> {
    let node = cfg.inspector.as_deref().ok_or(ApiError::RpcUnavailable)?;
    let (height, hash): (i64, String) = sqlx::query_as(
        "SELECT number,hash FROM blocks WHERE EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') ORDER BY number DESC LIMIT 1"
    ).fetch_optional(&cfg.db).await?.ok_or(ApiError::BadRequest("This tool requires an indexed live network."))?;
    let (id, anchor) = tokio::try_join!(
        rpc(node, "eth_chainId", json!([])),
        rpc(
            node,
            "eth_getBlockByNumber",
            json!([format!("0x{height:x}"), false])
        )
    )?;
    if quantity(&id)? != cfg.chain_id || anchor["hash"].as_str() != Some(hash.as_str()) {
        return Err(ApiError::RpcUnavailable);
    }
    Ok(node)
}

#[derive(Deserialize)]
struct Balance {
    address: String,
    block: Option<i64>,
    timestamp: Option<i64>,
    token: Option<String>,
}

async fn block_at(node: &Inspector, height: i64) -> Result<Value> {
    rpc(
        node,
        "eth_getBlockByNumber",
        json!([format!("0x{height:x}"), false]),
    )
    .await
}

async fn balance(State(cfg): State<Config>, Query(q): Query<Balance>) -> Result<Json<Value>> {
    let address = normalize_hex(&q.address, 40)?;
    let token = q
        .token
        .as_deref()
        .map(|s| normalize_hex(s, 40))
        .transpose()?;
    let _permit = SLOTS.try_acquire().map_err(|_| ApiError::RpcUnavailable)?;
    let node = network(&cfg).await?;
    let head = rpc(node, "eth_getBlockByNumber", json!(["latest", false])).await?;
    let top = quantity(&head["number"])?;
    let block = match (q.block, q.timestamp) {
        (None, None) => head,
        (Some(n), None) if (0..=top).contains(&n) => block_at(node, n).await?,
        (None, Some(t)) if t >= 0 => {
            if t >= quantity(&head["timestamp"])? {
                head
            } else {
                let mut chosen = block_at(node, 0).await?;
                if t < quantity(&chosen["timestamp"])? {
                    return Err(ApiError::BadRequest("The requested date predates genesis."));
                }
                let (mut lo, mut hi) = (0, top);
                while lo + 1 < hi {
                    let mid = lo + (hi - lo) / 2;
                    let block = block_at(node, mid).await?;
                    if quantity(&block["timestamp"])? <= t {
                        lo = mid;
                        chosen = block
                    } else {
                        hi = mid
                    }
                }
                chosen
            }
        }
        _ => return Err(ApiError::BadRequest("Choose one existing block or date.")),
    };
    let at = json!({"blockHash":block["hash"],"requireCanonical":true});
    let (raw, decimals) = if let Some(ref token) = token {
        let input = format!("0x70a08231{:0>64}", &address[2..]);
        let reply = node
            .rpc_response(
                "eth_call",
                json!([{"to":token,"data":input,"gas":"0x493e0"},at]),
            )
            .await?;
        let amount=reply["result"].as_str().filter(|s| s.len()==66).ok_or(ApiError::BadRequest("No token balance could be read at this block. The token or historical state may be unavailable."))?;
        let dec = node
            .rpc_response(
                "eth_call",
                json!([{"to":token,"data":"0x313ce567","gas":"0x493e0"},at]),
            )
            .await?;
        let decimals = dec["result"]
            .as_str()
            .filter(|v| v.len() == 66)
            .and_then(|v| v.parse::<U256>().ok())
            .and_then(|n| u8::try_from(n).ok());
        (amount.to_owned(), decimals)
    } else {
        let reply = node
            .rpc_response("eth_getBalance", json!([address, at]))
            .await?;
        (reply["result"].as_str().ok_or(ApiError::BadRequest("The node could not return a balance at this block. Historical queries require the corresponding archive state."))?.to_owned(),Some(18))
    };
    let amount = raw.parse::<U256>().map_err(|_| ApiError::RpcUnavailable)?;
    Ok(Json(
        json!({"address":address,"token":token,"raw":amount.to_string(),"decimals":decimals,"block":quantity(&block["number"])?,"hash":block["hash"],"timestamp":quantity(&block["timestamp"])?}),
    ))
}

#[derive(Deserialize)]
struct Signed {
    raw: String,
}

fn signed_chain(raw: &[u8]) -> Option<u64> {
    let first = *raw.first()?;
    let (mut list, legacy) = match first {
        1..=4 => (&raw[1..], false),
        0xc0..=0xff => (raw, true),
        _ => return None,
    };
    let mut payload = Header::decode_bytes(&mut list, true).ok()?;
    if !list.is_empty() {
        return None;
    }
    if first == 3 && payload.first().is_some_and(|v| *v >= 0xc0) {
        payload = Header::decode_bytes(&mut payload, true).ok()?;
    }
    let chain = if legacy {
        None
    } else {
        Some(u64::decode(&mut payload).ok()?)
    };
    // Skip the signable fields, then require the signature in the signed envelope.
    // Signature recovery and consensus validity are checked by the node.
    let remaining_fields = match first {
        1 => 7,
        2 => 8,
        3 => 10,
        4 => 9,
        _ => 6,
    };
    for _ in 0..remaining_fields {
        let h = Header::decode(&mut payload).ok()?;
        payload = payload.get(h.payload_length..)?;
    }
    let v = u64::decode(&mut payload).ok()?;
    let chain = match chain {
        Some(id) if v <= 1 => id,
        Some(_) => return None,
        None => v.checked_sub(35)? / 2,
    };
    for _ in 0..2 {
        let scalar = Header::decode_bytes(&mut payload, false).ok()?;
        if scalar.is_empty() || scalar.len() > 32 || scalar[0] == 0 {
            return None;
        }
    }
    (payload.is_empty() && chain > 0).then_some(chain)
}

async fn broadcast(State(cfg): State<Config>, Json(q): Json<Signed>) -> Result<impl IntoResponse> {
    let bytes = q
        .raw
        .strip_prefix("0x")
        .and_then(|v| hex::decode(v).ok())
        .ok_or(ApiError::BadRequest(
            "Enter signed transaction hex beginning with 0x.",
        ))?;
    if signed_chain(&bytes).is_none_or(|id| Some(id) != u64::try_from(cfg.chain_id).ok()) {
        return Err(ApiError::BadRequest(
            "A signed transaction bound to this network's chain ID is required.",
        ));
    }
    let _permit = SLOTS.try_acquire().map_err(|_| ApiError::RpcUnavailable)?;
    let node = network(&cfg).await?;
    let response = node
        .rpc_response("eth_sendRawTransaction", json!([q.raw]))
        .await?;
    if let Some(hash) = response["result"].as_str() {
        let hash = normalize_hex(hash, 64)?;
        return Ok((StatusCode::OK, Json(json!({"hash":hash}))));
    }
    let reason = response["error"]["message"]
        .as_str()
        .unwrap_or("The network declined the transaction.")
        .chars()
        .take(300)
        .collect::<String>();
    Ok((
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({"error":reason})),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_signed_replay_protected_envelopes() {
        for valid in [
            "f861800a82520894034d79b03390d4433d64ee1cc81cf93f1cea9f4e808082099ea0277fade478cd15f67d88caecc0c52dee447a4b9d4c89ac148d2adb54761ebde9a0669d08d2fefdbb0425802a1ea47367920aabdfb2fca82ea9f8bd809c801bcf3b",
            "01f8638204bd800a82520894034d79b03390d4433d64ee1cc81cf93f1cea9f4e8080c080a04c7b5c47b480d580765c8ecec2b7071856a635152b22db2a212eede792cabb7ea071b37341486bd0eb1a6c031682eb091fc014453f76db76caaa2687936b6812e4",
            "02f8648204bd80010a82520894034d79b03390d4433d64ee1cc81cf93f1cea9f4e8080c080a036e5834d2cd2125a6fe01e4e528997b40ccfc587ba2fa8a28ddc134d8ee66b05a03a6897de7f709748efeecc243a73077ddb4b0c1822e068a9e5ab6ba9f422b492",
            "04f8658204bd80010a82520894034d79b03390d4433d64ee1cc81cf93f1cea9f4e8080c0c001a057f9b1eafd334e163253f12f188aba18cc4e2b8c985d9e9d0408faccb9a66f2ca001843ef2c65608f3e394b2ea99c72fd13b0ec181051376ce7ccc2f7fa112d1a3",
        ] {
            let mut data = hex::decode(valid).unwrap();
            assert_eq!(signed_chain(&data), Some(1213));
            data.pop();
            assert_eq!(signed_chain(&data), None);
        }
        for invalid in ["02c101", "c98080808080801b0101", "c9808080808080258080"] {
            assert_eq!(signed_chain(&hex::decode(invalid).unwrap()), None);
        }
    }
}
