use super::*;
use alloy_primitives::Bytes;

const IMPLEMENTATION: &str = "0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc";
const BEACON: &str = "0xa3f0ad74e5423aebfd80d3ef4346578335a9a72aeaee59ff6cb3582b35133d50";

fn address_word(value: Value) -> Read<Option<String>> {
    let word = hex_id(&value, 64)?;
    if !word[2..26].bytes().all(|b| b == b'0') {
        return Ok(None);
    }
    let address = &word[26..];
    Ok((!address.bytes().all(|b| b == b'0')).then(|| format!("0x{address}")))
}

pub(super) async fn lookup(
    node: &Node,
    address: &str,
    hash: &str,
) -> Read<Option<(String, String)>> {
    let block = json!({"blockHash": hash, "requireCanonical": true});
    let slot = node
        .rpc("eth_getStorageAt", json!([address, IMPLEMENTATION, block]))
        .await?;
    let target = match address_word(slot)? {
        Some(target) => target,
        None => {
            let slot = node
                .rpc("eth_getStorageAt", json!([address, BEACON, block]))
                .await?;
            let Some(beacon) = address_word(slot)? else {
                return Ok(None);
            };
            let word = node
                .rpc(
                    "eth_call",
                    json!([{"to":beacon, "data":"0x5c60da1b"}, block]),
                )
                .await?;
            let Some(target) = address_word(word)? else {
                return Ok(None);
            };
            target
        }
    };
    if target == address {
        return Ok(None);
    }
    Ok(runtime_hash(node, &target, hash)
        .await?
        .map(|digest| (target, digest)))
}

pub(super) async fn runtime_hash(node: &Node, address: &str, hash: &str) -> Read<Option<String>> {
    let code = node
        .rpc(
            "eth_getCode",
            json!([address, {"blockHash":hash, "requireCanonical":true}]),
        )
        .await?;
    let code: Bytes = serde_json::from_value(code).map_err(|_| ReadError::Unavailable)?;
    Ok((!code.is_empty()).then(|| alloy_primitives::keccak256(code).to_string()))
}

pub(super) async fn implementation(
    State(cfg): State<Config>,
    Path(address): Path<String>,
) -> Result<Json<Option<Value>>> {
    let address = normalize_hex(&address, 40)?;
    let anchor: Option<(i64,String)> = sqlx::query_as(
        "SELECT number,hash FROM blocks WHERE EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
         AND EXISTS (SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1) ORDER BY number DESC LIMIT 1"
    ).bind(cfg.chain_id.to_string()).fetch_optional(&cfg.db).await?;
    let Some((height, hash)) = anchor else {
        return Ok(Json(None));
    };
    let node = NODE.as_ref().ok_or(ApiError::RpcUnavailable)?;
    let _slot = node
        .slots
        .try_acquire()
        .map_err(|_| ApiError::RpcUnavailable)?;
    let read = async {
        node.check_chain(cfg.chain_id).await?;
        lookup(node, &address, &hash).await
    };
    let target = tokio::time::timeout(Duration::from_secs(5), read)
        .await
        .map_err(|_| ApiError::RpcUnavailable)?
        .map_err(|_| ApiError::RpcUnavailable)?;
    let Some((target, code_hash)) = target else {
        return Ok(Json(None));
    };
    let verified: bool = sqlx::query_scalar(&format!(
        "SELECT EXISTS(SELECT {VERIFIED_CANONICAL} WHERE v.address=$1 AND v.code_hash=$2)"
    ))
    .bind(&target)
    .bind(code_hash)
    .fetch_one(&cfg.db)
    .await?;
    Ok(Json(Some(
        json!({"address":target,"verified":verified,"blockNumber":height,"blockHash":hash}),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;

    #[tokio::test]
    async fn reads_implementation_or_beacon_at_one_canonical_block() {
        let logic = format!("0x{}", "ab".repeat(20));
        let beacon = format!("0x{}", "cd".repeat(20));
        let hash = format!("0x{}", "01".repeat(32));
        let direct = format!("0x{}", "11".repeat(20));
        let indirect = format!("0x{}", "22".repeat(20));
        let handler = {
            let (hash, direct, logic, beacon) =
                (hash.clone(), direct.clone(), logic.clone(), beacon.clone());
            move |Json(req): Json<Value>| {
                let (hash, direct, logic, beacon) =
                    (hash.clone(), direct.clone(), logic.clone(), beacon.clone());
                async move {
                    let params = req["params"].as_array().unwrap();
                    assert_eq!(
                        params.last(),
                        Some(&json!({"blockHash":hash, "requireCanonical":true}))
                    );
                    let word = |address: &str| format!("0x{}{}", "0".repeat(24), &address[2..]);
                    let result = match req["method"].as_str().unwrap() {
                        "eth_getStorageAt"
                            if params[1] == IMPLEMENTATION && params[0] == direct =>
                        {
                            word(&logic)
                        }
                        "eth_getStorageAt" if params[1] == IMPLEMENTATION => {
                            format!("0x{}", "0".repeat(64))
                        }
                        "eth_getStorageAt" if params[1] == BEACON => word(&beacon),
                        "eth_call"
                            if params[0]["to"] == beacon && params[0]["data"] == "0x5c60da1b" =>
                        {
                            word(&logic)
                        }
                        "eth_getCode" if params[0] == logic => "0x6000".into(),
                        _ => panic!("Unexpected mock RPC call"),
                    };
                    Json(json!({"jsonrpc":"2.0","id":1,"result":result}))
                }
            }
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = Url::parse(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/", post(handler)))
                .await
                .unwrap()
        });
        let node = Node {
            endpoint: std::sync::RwLock::new(endpoint),
            client: Client::new(),
            slots: Semaphore::new(1),
            cache: Mutex::new(HashMap::new()),
        };
        for proxy in [direct, indirect] {
            let (target, digest) = lookup(&node, &proxy, &hash).await.unwrap().unwrap();
            assert_eq!(target, logic);
            assert_eq!(digest, alloy_primitives::keccak256([0x60, 0]).to_string());
        }
        server.abort();
    }

    #[test]
    fn accepts_only_padded_nonzero_addresses() {
        let id = "ab".repeat(20);
        assert_eq!(
            address_word(json!(format!("0x{}{id}", "0".repeat(24)))).unwrap(),
            Some(format!("0x{id}"))
        );
        assert_eq!(
            address_word(json!(format!("0x{}", "0".repeat(64)))).unwrap(),
            None
        );
        assert_eq!(
            address_word(json!(format!("0x{}", "a".repeat(64)))).unwrap(),
            None
        );
        assert!(address_word(json!("0x")).is_err());
    }
}
