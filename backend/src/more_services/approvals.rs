use crate::api::{Config, Pagination, Result, normalize_hex, snapshot};
use crate::inspector::Inspector;
use alloy_primitives::{U256, keccak256};
use axum::{
    Json,
    extract::{Query, State},
};
use futures_util::{StreamExt, stream};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Options {
    owner: String,
    standard: Option<String>,
}
async fn read_word(node: &Inspector, token: &str, data: String, hash: &str) -> Option<U256> {
    let r=node.rpc_response("eth_call",json!([{"to":token,"data":data,"gas":"0x3d090"},{"blockHash":hash,"requireCanonical":true}])).await.ok()?;
    let raw = r["result"].as_str()?.strip_prefix("0x")?;
    if raw.len() != 64 {
        return None;
    }
    U256::from_str_radix(raw, 16).ok()
}
const ZERO: &str = "0x0000000000000000000000000000000000000000";

async fn current(
    node: &Inspector,
    hash: &str,
    owner: &str,
    row: &Value,
) -> Option<(String, String)> {
    let token = row["token"].as_str()?;
    let spender = row["spender"].as_str()?;
    let ow = format!("{:0>64}", &owner[2..]);
    let sp = format!("{:0>64}", &spender[2..]);
    match row["kind"].as_str()? {
        "allowance" => Some((
            spender.into(),
            read_word(node, token, format!("0xdd62ed3e{ow}{sp}"), hash)
                .await?
                .to_string(),
        )),
        "operator" => {
            let allowed = read_word(node, token, format!("0xe985e9c5{ow}{sp}"), hash).await?;
            (allowed <= U256::from(1)).then(|| (spender.into(), allowed.to_string()))
        }
        "token" => {
            let id = row["idHex"].as_str()?.strip_prefix("0x")?;
            let current_owner = read_word(node, token, format!("0x6352211e{id}"), hash).await?;
            if current_owner != U256::from_str_radix(&owner[2..], 16).ok()? {
                return Some((spender.into(), "0".into()));
            }
            let current_spender = read_word(node, token, format!("0x081812fc{id}"), hash).await?;
            if current_spender.bit_len() > 160 {
                return None;
            }
            let current_spender = format!("0x{current_spender:040x}");
            let active = if current_spender == ZERO { "0" } else { "1" };
            Some((current_spender, active.into()))
        }
        _ => None,
    }
}

pub(super) async fn list(
    State(cfg): State<Config>,
    Query(o): Query<Options>,
    Query(p): Query<Pagination>,
) -> Result<Json<Value>> {
    let window = p.window()?;
    let owner = normalize_hex(&o.owner, 40)?;
    let standard = o.standard.as_deref().filter(|s| !s.is_empty());
    if standard.is_some_and(|s| !matches!(s, "ERC-20" | "ERC-721" | "ERC-1155" | "NFT")) {
        return Err(crate::api::ApiError::BadRequest("Unknown token standard."));
    }
    let topic = format!("0x{:0>64}", &owner[2..]);
    let approval = keccak256("Approval(address,address,uint256)").to_string();
    let operator = keccak256("ApprovalForAll(address,address,bool)").to_string();
    let mut db = snapshot(&cfg.db).await?;
    let anchor:Option<(i64,String,String)>=sqlx::query_as("SELECT b.number,b.hash,m.value FROM blocks b CROSS JOIN explorer_meta m WHERE m.key='genesis_hash' AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1) AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') ORDER BY b.number DESC LIMIT 1")
       .bind(cfg.chain_id.to_string()).fetch_optional(&mut *db).await?;
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM more_event_queue")
        .fetch_one(&mut *db)
        .await?;
    // ERC-721 approvals are replaced per token ID. Allowances and blanket permissions
    // are independent for each owner/spender pair.
    let cte="WITH parsed AS (SELECT l.*, CASE WHEN topics[1]=$3 THEN 'operator' WHEN cardinality(topics)=4 THEN 'token' ELSE 'allowance' END AS kind FROM more_event_logs l
        WHERE topics[2]=$1 AND topics[3] ~ '^0x0{24}[0-9a-f]{40}$' AND
        ((topics[1]=$2 AND ((cardinality(topics)=3 AND length(data)=66) OR (cardinality(topics)=4 AND data='0x')))
          OR (topics[1]=$3 AND cardinality(topics)=3 AND data IN ('0x'||repeat('0',64),'0x'||repeat('0',63)||'1')))),
        latest AS (SELECT DISTINCT ON (address,kind,CASE WHEN kind='token' THEN topics[4] ELSE topics[3] END) * FROM parsed
        ORDER BY address,kind,CASE WHEN kind='token' THEN topics[4] ELSE topics[3] END,block_number DESC,log_index DESC)";
    let filtered = "FROM latest l LEFT JOIN tokens t ON t.address=l.address WHERE ($4::text IS NULL OR CASE l.kind WHEN 'allowance' THEN 'ERC-20' WHEN 'token' THEN 'ERC-721' ELSE coalesce(t.standard,'NFT') END=$4)";
    let total: i64 = sqlx::query_scalar(&format!("{cte} SELECT count(*) {filtered}"))
        .bind(&topic)
        .bind(&approval)
        .bind(&operator)
        .bind(standard)
        .fetch_one(&mut *db)
        .await?;
    let rows:Vec<Value>=sqlx::query_scalar(&format!("{cte} SELECT jsonb_build_object('token',l.address,'spender','0x'||right(l.topics[3],40),
        'kind',l.kind,'idHex',l.topics[4],'standard',CASE l.kind WHEN 'allowance' THEN 'ERC-20' WHEN 'token' THEN 'ERC-721' ELSE coalesce(l.standard,'NFT') END,
        'symbol',l.symbol,'decimals',l.decimals,'txHash',l.tx_hash,'block',l.block_number,'timestamp',b.timestamp)
        FROM (SELECT l.*,t.symbol,t.decimals,t.standard {filtered}) l JOIN blocks b ON b.number=l.block_number ORDER BY l.block_number DESC,l.log_index DESC LIMIT $5 OFFSET $6"))
        .bind(&topic).bind(&approval).bind(&operator).bind(standard).bind(window.size).bind(window.offset).fetch_all(&mut *db).await?;
    db.commit().await?;
    let (height, hash, genesis) = anchor.unwrap_or_default();
    let node = cfg.inspector.as_deref();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(4);
    let items = stream::iter(rows)
        .map(|mut row| {
            let hash = &hash;
            let owner = &owner;
            async move {
                let val = if let Some(n) = node
                    && !hash.is_empty()
                {
                    tokio::time::timeout_at(deadline, current(n, hash, owner, &row))
                        .await
                        .ok()
                        .flatten()
                } else {
                    None
                };
                if let Some((spender, value)) = val {
                    row["spender"] = json!(spender);
                    row["value"] = json!(value);
                } else {
                    row["value"] = Value::Null;
                }
                row
            }
        })
        .buffered(6)
        .collect::<Vec<_>>()
        .await;
    Ok(Json(
        json!({"items":items,"total":total,"page":window.page,"pageSize":window.size,"pending":pending,
        "chainId":cfg.chain_id,"blockNumber":height,"blockHash":hash,"genesisHash":genesis}),
    ))
}
