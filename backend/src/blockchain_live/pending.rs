use super::*;
use std::collections::HashSet;

fn row(tx: &Value, pool: &str) -> Read<Value> {
    Ok(
        json!({"hash":hex_id(&tx["hash"],64)?,"from":hex_id(&tx["from"],40)?,
        "to":tx.get("to").filter(|v|!v.is_null()).map(|v|hex_id(v,40)).transpose()?,
        "value":decimal(&tx["value"])?,"gas":hex_i64(&tx["gas"])?,"nonce":hex_i64(&tx["nonce"])?,
        "gasPrice":tx.get("gasPrice").or_else(||tx.get("maxFeePerGas")).filter(|v|!v.is_null()).map(decimal).transpose()?,"pool":pool}),
    )
}

pub(super) async fn read(node: &Node) -> Read<Rows> {
    let mut rows = Rows::new(
        "ready",
        "Pending and nonce-queued transactions currently visible to this node. Ordered by pool, sender and nonce.",
    );
    let mut seen = HashSet::new();
    match node.rpc("txpool_content", json!([])).await {
        Ok(pool) => {
            for kind in ["pending", "queued"] {
                for nonces in pool[kind]
                    .as_object()
                    .ok_or(ReadError::Unavailable)?
                    .values()
                {
                    for tx in nonces.as_object().ok_or(ReadError::Unavailable)?.values() {
                        let item = row(tx, kind)?;
                        if seen.insert(item["hash"].as_str().unwrap_or("").to_owned()) {
                            rows.items.push(item)
                        }
                    }
                }
            }
        }
        Err(ReadError::Disabled) => {
            let block = node
                .rpc("eth_getBlockByNumber", json!(["pending", true]))
                .await?;
            // Some clients assign a hash to proposed blocks. Only reject an actual mined alias.
            if let Some(hash) = block["hash"].as_str()
                && hash.trim_start_matches("0x").bytes().any(|b| b != b'0')
            {
                let canonical = node
                    .rpc("eth_getBlockByNumber", json!([block["number"], false]))
                    .await?;
                if canonical["hash"]
                    .as_str()
                    .is_some_and(|h| h.eq_ignore_ascii_case(hash))
                {
                    return Ok(Rows::new(
                        "unsupported",
                        "The node does not publish a transaction pool and returned a mined block for the pending tag.",
                    ));
                }
            }
            rows = Rows::new(
                "partial",
                "Transactions selected for the node’s pending block. The full transaction pool is unavailable.",
            );
            for tx in block["transactions"]
                .as_array()
                .ok_or(ReadError::Unavailable)?
            {
                rows.items.push(row(tx, "pending")?)
            }
        }
        Err(e) => return Err(e),
    }
    rows.items.sort_unstable_by(|a, b| {
        (
            a["pool"].as_str(),
            a["from"].as_str(),
            a["nonce"].as_i64(),
            a["hash"].as_str(),
        )
            .cmp(&(
                b["pool"].as_str(),
                b["from"].as_str(),
                b["nonce"].as_i64(),
                b["hash"].as_str(),
            ))
    });
    Ok(rows)
}
