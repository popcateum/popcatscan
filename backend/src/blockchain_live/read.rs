use super::*;
use alloy_json_abi::{JsonAbi, StateMutability};
use alloy_primitives::{Address, B256, Bytes, hex};
use axum::{
    extract::{DefaultBodyLimit, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use serde::Serialize;

const MAX_INPUT: usize = 64 * 1024;
const CALL_GAS: &str = "0x989680"; // 10 million gas.
const NO_INTERFACE: &str = "No verified contract ABI is available at this address.";
const CHANGED: &str = "The verified code or proxy implementation has changed. Reload the contract.";
static CALLS: Semaphore = Semaphore::const_new(6);

pub(super) fn router() -> Router<Config> {
    Router::new()
        .route("/api/contract/{address}/interface", get(interface))
        .route("/api/contract/{address}/read", post(call))
        .layer(DefaultBodyLimit::max(MAX_INPUT * 2 + 2048))
}

#[derive(Debug)]
struct Failure(StatusCode, Value);
impl Failure {
    fn new(status: StatusCode, message: &str) -> Self {
        Self(status, json!({"error":message}))
    }
}
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (
            self.0,
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(self.1),
        )
            .into_response()
    }
}
impl From<ReadError> for Failure {
    fn from(_: ReadError) -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "The canonical RPC state is temporarily unavailable.",
        )
    }
}
impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error,"could not load the verified contract ABI");
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "The verification database is unavailable.",
        )
    }
}
type WebResult<T> = std::result::Result<T, Failure>;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Options {
    #[serde(default)]
    proxy: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Call {
    data: Bytes,
    abi_address: Address,
    code_hash: B256,
    #[serde(default)]
    proxy: bool,
    from: Option<Address>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Interface {
    address: String,
    abi_address: String,
    code_hash: String,
    abi: Value,
    chain_id: i64,
    genesis_hash: String,
    block_number: i64,
    block_hash: String,
}

fn node_access() -> WebResult<(&'static Node, tokio::sync::SemaphorePermit<'static>)> {
    let node = NODE.as_ref().ok_or(ReadError::Unavailable)?;
    let permit = CALLS.try_acquire().map_err(|_| {
        Failure::new(
            StatusCode::TOO_MANY_REQUESTS,
            "The contract reader is busy. Try again shortly.",
        )
    })?;
    Ok((node, permit))
}

async fn bind_interface(
    cfg: &Config,
    node: &Node,
    address: &str,
    proxy: bool,
) -> WebResult<Interface> {
    let address = normalize_hex(address, 40)
        .map_err(|_| Failure::new(StatusCode::BAD_REQUEST, "Invalid contract address."))?;
    let genesis_hash: String = sqlx::query_scalar(
        "SELECT value FROM explorer_meta WHERE key='genesis_hash'
         AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
         AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)",
    )
    .bind(cfg.chain_id.to_string())
    .fetch_optional(&cfg.db)
    .await?
    .ok_or_else(|| Failure::new(StatusCode::NOT_FOUND, NO_INTERFACE))?;
    let (_, genesis, head) = tokio::try_join!(
        node.check_chain(cfg.chain_id),
        node.rpc("eth_getBlockByNumber", json!(["0x0", false])),
        node.rpc("eth_getBlockByNumber", json!(["latest", false]))
    )?;
    if hex_id(&genesis["hash"], 64)? != genesis_hash {
        return Err(ReadError::Unavailable.into());
    }
    let block_hash = hex_id(&head["hash"], 64)?;
    let block_number = hex_i64(&head["number"])?;
    let binding = if proxy {
        proxy::lookup(node, &address, &block_hash).await?
    } else {
        proxy::runtime_hash(node, &address, &block_hash)
            .await?
            .map(|hash| (address.clone(), hash))
    };
    let (abi_address, code_hash) =
        binding.ok_or_else(|| Failure::new(StatusCode::NOT_FOUND, NO_INTERFACE))?;
    let record: Option<(Option<Value>, String)> = sqlx::query_as(&format!(
        "SELECT v.abi,v.code_hash {VERIFIED_CANONICAL} WHERE v.address=$1"
    ))
    .bind(&abi_address)
    .fetch_optional(&cfg.db)
    .await?;
    let (abi, verified_hash) =
        record.ok_or_else(|| Failure::new(StatusCode::NOT_FOUND, NO_INTERFACE))?;
    if verified_hash != code_hash {
        return Err(Failure::new(StatusCode::CONFLICT, CHANGED));
    }
    let abi = abi.ok_or_else(|| Failure::new(StatusCode::NOT_FOUND, NO_INTERFACE))?;
    Ok(Interface {
        address,
        abi_address,
        code_hash,
        abi,
        chain_id: cfg.chain_id,
        genesis_hash,
        block_number,
        block_hash,
    })
}

async fn interface(
    State(cfg): State<Config>,
    Path(address): Path<String>,
    Query(o): Query<Options>,
) -> WebResult<impl IntoResponse> {
    let (node, _slot) = node_access()?;
    let result = bind_interface(&cfg, node, &address, o.proxy).await?;
    Ok((
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(result),
    ))
}

fn check_call(request: &Call, binding: &Interface) -> WebResult<()> {
    if format!("{:#x}", request.abi_address) != binding.abi_address
        || request.code_hash.to_string() != binding.code_hash
    {
        return Err(Failure::new(StatusCode::CONFLICT, CHANGED));
    }
    let abi = JsonAbi::deserialize(&binding.abi).map_err(|_| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "The stored ABI could not be read.",
        )
    })?;
    let mut matching = abi
        .functions()
        .filter(|f| request.data.starts_with(f.selector().as_slice()));
    let f = matching
        .next()
        .filter(|f| {
            matches!(
                f.state_mutability,
                StateMutability::Pure | StateMutability::View
            )
        })
        .ok_or_else(|| {
            Failure::new(
                StatusCode::BAD_REQUEST,
                "Select a view or pure function from the verified ABI.",
            )
        })?;
    if matching.next().is_some() {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "The ABI contains an ambiguous function selector.",
        ));
    }
    if f.inputs.is_empty() && request.data.len() != 4 {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "This function takes no arguments.",
        ));
    }
    if (request.data.len() - 4) / 32 < f.inputs.len() {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "Missing ABI-encoded arguments.",
        ));
    }
    Ok(())
}

fn call_result(reply: Value) -> WebResult<Bytes> {
    if let Some(err) = reply.get("error") {
        let msg = err["message"].as_str().unwrap_or_default();
        let lower = msg.to_ascii_lowercase();
        let data = err["data"]
            .as_str()
            .filter(|s| s.len() <= 32770 && s.starts_with("0x") && hex::decode(s).is_ok());
        if err["code"] == 3
            || lower.contains("revert")
            || lower.contains("out of gas")
            || lower.contains("invalid opcode")
            || data.is_some()
        {
            let message = if msg.is_empty() {
                "Contract execution failed".into()
            } else {
                msg.chars().take(512).collect::<String>()
            };
            return Err(Failure(
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error":message,"data":data}),
            ));
        }
        return Err(ReadError::Unavailable.into());
    }
    reply["result"]
        .as_str()
        .and_then(|s| s.parse::<Bytes>().ok())
        .ok_or_else(|| ReadError::Unavailable.into())
}

async fn call(
    State(cfg): State<Config>,
    Path(address): Path<String>,
    body: std::result::Result<Json<Call>, JsonRejection>,
) -> WebResult<impl IntoResponse> {
    let Json(request) =
        body.map_err(|e| Failure::new(e.status(), "Invalid contract read request."))?;
    if request.data.len() < 4
        || request.data.len() > MAX_INPUT
        || !(request.data.len() - 4).is_multiple_of(32)
    {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "Invalid ABI-encoded calldata or input exceeds 64 KiB.",
        ));
    }
    let (node, _slot) = node_access()?;
    let interface = bind_interface(&cfg, node, &address, request.proxy)
        .await
        .map_err(|e| {
            if e.0 == StatusCode::NOT_FOUND {
                Failure::new(StatusCode::CONFLICT, CHANGED)
            } else {
                e
            }
        })?;
    check_call(&request, &interface)?;
    let mut tx = json!({"to":interface.address,"data":request.data,"gas":CALL_GAS});
    if let Some(from) = request.from {
        tx["from"] = json!(from);
    }
    let at = json!({"blockHash": interface.block_hash, "requireCanonical":true});
    let output = call_result(node.rpc_response("eth_call", json!([tx, at])).await?)?;
    Ok((
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(json!({
            "result":output,"blockHash":interface.block_hash,"blockNumber":interface.block_number
        })),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::keccak256;

    fn function(name: &str, mutability: &str, inputs: Value) -> Value {
        json!({"type":"function","name":name,"stateMutability":mutability,"inputs":inputs,"outputs":[]})
    }

    fn binding() -> Interface {
        Interface {
            address: format!("{:#x}", Address::repeat_byte(1)),
            abi_address: format!("{:#x}", Address::repeat_byte(2)),
            code_hash: B256::repeat_byte(3).to_string(),
            abi: json!([
                function("lookup", "view", json!([])),
                function(
                    "lookup",
                    "pure",
                    json!([{"name":"pair","type":"tuple","components":[{"name":"a","type":"address"},{"name":"n","type":"uint256"}]}])
                ),
                function("change", "nonpayable", json!([]))
            ]),
            chain_id: 1213,
            genesis_hash: B256::ZERO.to_string(),
            block_number: 15,
            block_hash: B256::repeat_byte(4).to_string(),
        }
    }

    fn request(signature: &str, arg_bytes: usize) -> Call {
        let mut data = keccak256(signature.as_bytes())[..4].to_vec();
        data.resize(data.len() + arg_bytes, 0);
        Call {
            data: data.into(),
            abi_address: Address::repeat_byte(2),
            code_hash: B256::repeat_byte(3),
            proxy: true,
            from: None,
        }
    }

    #[test]
    fn allows_only_published_read_overloads_and_matches_proxy_binding() {
        let interface = binding();
        assert!(check_call(&request("lookup()", 0), &interface).is_ok());
        assert!(check_call(&request("lookup((address,uint256))", 64), &interface).is_ok());
        for (signature, size) in [
            ("lookup()", 32),
            ("lookup((address,uint256))", 0),
            ("unknown()", 0),
            ("change()", 0),
        ] {
            assert_eq!(
                check_call(&request(signature, size), &interface)
                    .unwrap_err()
                    .0,
                StatusCode::BAD_REQUEST
            );
        }
        let mut call = request("lookup()", 0);
        call.abi_address = Address::repeat_byte(1);
        assert_eq!(
            check_call(&call, &interface).unwrap_err().0,
            StatusCode::CONFLICT
        );
        call.abi_address = Address::repeat_byte(2);
        call.code_hash = B256::ZERO;
        assert_eq!(
            check_call(&call, &interface).unwrap_err().0,
            StatusCode::CONFLICT
        );
    }

    #[test]
    fn distinguishes_reverts_from_unavailable_rpc_state() {
        let reverted = call_result(
            json!({"error":{"code":3,"message":"execution reverted","data":"0xd92e233d"}}),
        )
        .unwrap_err();
        assert_eq!(reverted.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(reverted.1["data"], "0xd92e233d");
        assert_eq!(
            call_result(json!({"error":{"code":-32000,"message":"header not found"}}))
                .unwrap_err()
                .0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(call_result(json!({"result":"0x"})).unwrap(), Bytes::new());
        assert!(
            serde_json::from_value::<Call>(
                json!({"abiAddress":Address::ZERO,"codeHash":B256::ZERO,"data":"0x","value":"0x01"})
            )
            .is_err()
        );
    }
}
