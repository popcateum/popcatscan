use std::collections::BTreeMap;

use alloy_primitives::U256;
use futures_util::{StreamExt, stream};

use super::*;

pub(super) async fn read(node: &Node, db: &PgPool) -> Read<Rows> {
    let header = node
        .rpc("eth_getBlockByNumber", json!(["latest", false]))
        .await?;
    let block = hex_i64(&header["number"])?;
    let hash = hex_id(&header["hash"], 64)?;
    let root = hex_id(&header["stateRoot"], 64)?;
    let mut balances = BTreeMap::new();
    let mut cursor = format!("0x{:064x}", 0);
    let mut unknown = false;
    let mut complete = false;
    let mut fallback = false;
    for _ in 0..40 {
        let page = match node
            .rpc(
                "debug_accountRange",
                json!([hash, cursor, 256, true, true, true]),
            )
            .await
        {
            Ok(page) => page,
            Err(ReadError::Disabled) if balances.is_empty() => {
                fallback = true;
                break;
            }
            Err(e) => return Err(e),
        };
        let page_root = page["root"].as_str().unwrap_or("").trim_start_matches("0x");
        if !page_root.eq_ignore_ascii_case(&root[2..]) {
            return Err(ReadError::Unavailable);
        }
        for (id, account) in page["accounts"].as_object().ok_or(ReadError::Unavailable)? {
            let amount = U256::from_str_radix(
                account["balance"].as_str().ok_or(ReadError::Unavailable)?,
                10,
            )
            .map_err(|_| ReadError::Unavailable)?;
            if amount.is_zero() {
                continue;
            }
            let Ok(address) = normalize_hex(id, 40) else {
                unknown = true;
                continue;
            };
            balances.insert(address, amount);
        }
        if page["next"].is_null() {
            complete = true;
            break;
        }
        let next = hex_id(&page["next"], 64)?;
        if next <= cursor {
            return Err(ReadError::Unavailable);
        }
        cursor = next;
    }
    if fallback {
        // Limit discovery to indexed wallet activity on nodes without state iteration.
        let candidates:Vec<String>=sqlx::query_scalar(
            "SELECT DISTINCT address FROM (SELECT from_address address FROM (SELECT from_address FROM transactions ORDER BY block_number DESC,transaction_index DESC LIMIT 256) a
             UNION ALL SELECT to_address FROM (SELECT to_address FROM transactions ORDER BY block_number DESC,transaction_index DESC LIMIT 256) b
             UNION ALL SELECT miner FROM (SELECT miner FROM blocks ORDER BY number DESC LIMIT 256) c) d WHERE address IS NOT NULL ORDER BY address LIMIT 128")
            .fetch_all(db).await.map_err(|_|ReadError::Unavailable)?;
        let mut tasks = stream::iter(candidates)
            .map(|address| {
                let hash = hash.clone();
                async move {
                    let reply = node
                        .rpc(
                            "eth_getBalance",
                            json!([&address,{"blockHash":hash,"requireCanonical":true}]),
                        )
                        .await?;
                    let value = U256::from_str_radix(
                        reply
                            .as_str()
                            .and_then(|s| s.strip_prefix("0x"))
                            .ok_or(ReadError::Unavailable)?,
                        16,
                    )
                    .map_err(|_| ReadError::Unavailable)?;
                    Ok::<_, ReadError>((address, value))
                }
            })
            .buffer_unordered(8);
        while let Some(item) = tasks.next().await {
            let (a, v) = item?;
            if !v.is_zero() {
                balances.insert(a, v);
            }
        }
    }
    let confirmation = node
        .rpc(
            "eth_getBlockByNumber",
            json!([format!("0x{block:x}"), false]),
        )
        .await?;
    if hex_id(&confirmation["hash"], 64)? != hash {
        return Err(ReadError::Unavailable);
    }
    let mut ranked: Vec<_> = balances.into_iter().collect();
    ranked.sort_unstable_by(|(a, x), (b, y)| y.cmp(x).then_with(|| a.cmp(b)));
    let mut rows = if fallback {
        Rows::new(
            "partial",
            "Positive balances from up to 128 addresses found in the latest 256 indexed transactions and blocks. This node does not expose state enumeration.",
        )
    } else if !complete || unknown {
        Rows::new(
            "partial",
            "Ranked positive balances among named accounts in up to 10,240 state entries. This snapshot could not enumerate every address.",
        )
    } else {
        Rows::new(
            "ready",
            "All positive native balances enumerated from a single canonical state root, including addresses that predate local transaction history.",
        )
    };
    rows.from = Some(block);
    rows.to = Some(block);
    let block_indexed: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM blocks WHERE number=$1 AND hash=$2)")
            .bind(block)
            .bind(&hash)
            .fetch_one(db)
            .await
            .map_err(|_| ReadError::Unavailable)?;
    rows.items = ranked.into_iter().map(|(address,balance)|json!({"address":address,"balance":balance.to_string(),"blockNumber":block,"blockIndexed":block_indexed})).collect();
    Ok(rows)
}
