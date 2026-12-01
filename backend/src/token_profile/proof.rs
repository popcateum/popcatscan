use alloy_primitives::{Address, Bytes, Signature, eip191_hash_message};
use alloy_sol_types::SolValue;
use serde_json::{Value, json};

use crate::{
    api::{ApiError, Config, Result},
    inspector::Inspector,
};

use super::Anchor;

async fn rpc(node: &Inspector, method: &str, params: Value) -> Result<Value> {
    let reply = node.rpc_response(method, params).await?;
    reply
        .get("result")
        .filter(|_| reply.get("error").is_none())
        .cloned()
        .ok_or(ApiError::RpcUnavailable)
}

async fn call(node: &Inspector, to: &str, data: &str, hash: &str) -> Result<Option<Bytes>> {
    let reply = node.rpc_response("eth_call", json!([{"to":to,"data":data,"gas":"0x7a120"},{"blockHash":hash,"requireCanonical":true}])).await?;
    if let Some(err) = reply.get("error") {
        // An unknown selector typically reverts without reason. RPC errors, exhausted
        // gas and explicit policy reverts cannot grant the deployer fallback.
        if err["message"]
            .as_str()
            .is_some_and(|m| m.eq_ignore_ascii_case("execution reverted"))
            && (err["data"].is_null() || err["data"] == "0x")
        {
            return Ok(None);
        }
        return Err(ApiError::RpcUnavailable);
    }
    let raw = reply["result"].as_str().ok_or(ApiError::RpcUnavailable)?;
    let bytes = raw.parse::<Bytes>().map_err(|_| ApiError::RpcUnavailable)?;
    Ok((!bytes.is_empty()).then_some(bytes))
}

fn eoa_signature(wallet: &str, message: &str, signature: &[u8]) -> bool {
    Signature::from_raw(signature)
        .ok()
        .and_then(|s| s.recover_address_from_msg(message.as_bytes()).ok())
        .is_some_and(|address| wallet.parse::<Address>().ok() == Some(address))
}

pub(crate) async fn signed(
    node: &Inspector,
    wallet: &str,
    message: &str,
    signature: &str,
    hash: &str,
) -> Result<()> {
    let bad =
        || ApiError::BadRequest("The signature does not match this wallet and signed message.");
    if signature.len() > 2 + 8192 * 2 || !signature.starts_with("0x") {
        return Err(bad());
    }
    let bytes = signature.parse::<Bytes>().map_err(|_| bad())?;
    if eoa_signature(wallet, message, &bytes) {
        return Ok(());
    }
    // Contract wallets (including multisigs) validate the same EIP-191 message.
    let digest = eip191_hash_message(message.as_bytes());
    let mut calldata = vec![0x16, 0x26, 0xba, 0x7e];
    calldata.extend((digest, bytes).abi_encode_params());
    let result = call(node, wallet, &Bytes::from(calldata).to_string(), hash).await?;
    let mut magic = [0u8; 32];
    magic[..4].copy_from_slice(&[0x16, 0x26, 0xba, 0x7e]);
    if result
        .as_ref()
        .is_some_and(|bytes| bytes.as_ref() == &magic[..])
    {
        Ok(())
    } else {
        Err(bad())
    }
}

async fn direct_deployment(
    cfg: &Config,
    node: &Inspector,
    address: &str,
    wallet: &str,
    tx: Option<&str>,
    anchor: &Anchor,
) -> Result<()> {
    let denied = || {
        ApiError::BadRequest(
            "Direct deployment requires the original successful creation transaction from this wallet.",
        )
    };
    let tx = tx.ok_or_else(denied)?;
    let deployment: Option<(String,i64)> = sqlx::query_as(
        "SELECT b.hash,b.number FROM transactions t JOIN blocks b ON b.number=t.block_number
         WHERE t.hash=$1 AND t.from_address=$2 AND t.to_address IS NULL AND t.status IS TRUE AND b.number<=$3")
        .bind(tx).bind(wallet).bind(anchor.height).fetch_optional(&cfg.db).await?;
    let (block, height) = deployment.ok_or_else(denied)?;
    let (receipt, canonical) = tokio::try_join!(
        rpc(node, "eth_getTransactionReceipt", json!([tx])),
        rpc(
            node,
            "eth_getBlockByNumber",
            json!([format!("0x{height:x}"), false])
        )
    )?;
    let matches = |field: &Value, expected: &str| {
        field
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(expected))
    };
    if !matches(&receipt["contractAddress"], address)
        || !matches(&receipt["from"], wallet)
        || !matches(&receipt["transactionHash"], tx)
        || !matches(&receipt["blockHash"], &block)
        || !matches(&canonical["hash"], &block)
        || receipt["status"] != "0x1"
        || receipt.get("to") != Some(&Value::Null)
    {
        return Err(denied());
    }
    Ok(())
}

// Recheck ownership at the RPC head even when the indexer follows with confirmations.
// Only publish once this exact authorization block enters the canonical blocks table.
async fn latest_hash(node: &Inspector, anchor: &Anchor) -> Result<String> {
    let height = rpc(node, "eth_blockNumber", json!([])).await?;
    let height = height
        .as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .and_then(|s| i64::from_str_radix(s, 16).ok())
        .ok_or(ApiError::RpcUnavailable)?;
    if height < anchor.height {
        return Err(ApiError::RpcUnavailable);
    }
    if height == anchor.height {
        return Ok(anchor.hash.clone());
    }
    let (indexed, latest) = tokio::try_join!(
        rpc(
            node,
            "eth_getBlockByNumber",
            json!([format!("0x{:x}", anchor.height), false])
        ),
        rpc(
            node,
            "eth_getBlockByNumber",
            json!([format!("0x{height:x}"), false])
        )
    )?;
    if indexed["hash"].as_str() != Some(anchor.hash.as_str())
        || latest["number"] != format!("0x{height:x}")
    {
        return Err(ApiError::RpcUnavailable);
    }
    crate::api::normalize_hex(latest["hash"].as_str().unwrap_or(""), 64)
        .map_err(|_| ApiError::RpcUnavailable)
}

pub(super) async fn authorize(
    cfg: &Config,
    anchor: &Anchor,
    address: &str,
    wallet: &str,
    tx: Option<&str>,
    message: &str,
    signature: &str,
) -> Result<(&'static str, String)> {
    let node = cfg.inspector.as_ref().ok_or(ApiError::RpcUnavailable)?;
    if rpc(node, "eth_chainId", json!([]))
        .await?
        .as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .and_then(|s| i64::from_str_radix(s, 16).ok())
        != Some(cfg.chain_id)
    {
        return Err(ApiError::RpcUnavailable);
    }
    let hash = latest_hash(node, anchor).await?;
    let at = json!({"blockHash":hash,"requireCanonical":true});
    let code = rpc(node, "eth_getCode", json!([address, at])).await?;
    if !code
        .as_str()
        .and_then(|s| s.parse::<Bytes>().ok())
        .is_some_and(|bytes| !bytes.is_empty())
    {
        return Err(ApiError::BadRequest(
            "No contract bytecode was found at this address.",
        ));
    }
    signed(node, wallet, message, signature, &hash).await?;
    let owner = call(node, address, "0x8da5cb5b", &hash).await?;
    if let Some(raw) = owner {
        if raw.len() != 32 {
            return Err(ApiError::BadRequest(
                "The contract returned an invalid owner.",
            ));
        }
        let owner = Address::abi_decode_validate(&raw)
            .map_err(|_| ApiError::BadRequest("The contract returned an invalid owner."))?;
        if wallet.parse::<Address>().ok() == Some(owner) && owner != Address::ZERO {
            return Ok(("owner", hash));
        }
        return Err(ApiError::BadRequest(
            "Only the current contract owner can submit this profile.",
        ));
    }
    let check_admin = format!("0x91d14854{:064x}{:0>64}", 0, &wallet[2..]);
    if let Some(raw) = call(node, address, &check_admin, &hash).await? {
        if raw.len() != 32 {
            return Err(ApiError::BadRequest(
                "The contract returned an invalid admin role.",
            ));
        }
        let is_admin = bool::abi_decode_validate(&raw)
            .map_err(|_| ApiError::BadRequest("The contract returned an invalid admin role."))?;
        return if is_admin {
            Ok(("default_admin", hash))
        } else {
            Err(ApiError::BadRequest(
                "This wallet does not hold the contract's default admin role.",
            ))
        };
    }
    direct_deployment(cfg, node, address, wallet, tx, anchor).await?;
    Ok(("deployer", hash))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eip191_signatures_bind_the_wallet_and_message() {
        let sig: Signature = "0xb91467e570a6466aa9e9876cbcd013baba02900b8979d43fe208a4a4f339f5fd6007e74cd82e037b800186422fc2da167c747ef045e5d18a5f5d4300f8e1a0291c".parse().unwrap();
        let wallet = "0x2c7536e3605d9c16a7a3d7b1898e529396a65c23";
        assert!(eoa_signature(wallet, "Some data", &sig.as_bytes()));
        assert!(!eoa_signature(wallet, "different", &sig.as_bytes()));
        assert!(!eoa_signature(
            "0x0000000000000000000000000000000000000000",
            "Some data",
            &sig.as_bytes()
        ));
    }
}
