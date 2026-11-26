use std::collections::{HashMap, HashSet};

use futures_util::{StreamExt, stream};

use super::*;

fn trace_path(path: &[usize]) -> String {
    path.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

fn children(
    frame: &Value,
    inherited_success: bool,
    path: &mut Vec<usize>,
    hash: &str,
    rows: &mut Vec<Value>,
) -> Read<()> {
    let success = inherited_success && frame.get("error").is_none_or(Value::is_null);
    if !path.is_empty() {
        let from = hex_id(&frame["from"], 40)?;
        let to = frame
            .get("to")
            .filter(|v| !v.is_null())
            .map(|v| hex_id(v, 40))
            .transpose()?;
        let kind = frame["type"].as_str().ok_or(ReadError::Unavailable)?;
        let value = frame
            .get("value")
            .map(decimal)
            .transpose()?
            .unwrap_or_else(|| "0".into());
        rows.push(json!({"hash":hash,"from":from,"to":to,"type":kind,"value":value,"traceAddress":trace_path(path),"success":success}));
    }
    if let Some(calls) = frame.get("calls") {
        for (index, child) in calls
            .as_array()
            .ok_or(ReadError::Unavailable)?
            .iter()
            .enumerate()
        {
            path.push(index);
            children(child, success, path, hash, rows)?;
            path.pop();
        }
    }
    Ok(())
}

fn parity_items(traces: &[Value], hashes: &HashSet<String>) -> Read<Vec<Value>> {
    let mut failures = HashSet::new();
    let mut roots = HashSet::new();
    let mut calls = Vec::new();
    for trace in traces {
        if trace["type"] == "reward" {
            continue;
        }
        let hash = hex_id(&trace["transactionHash"], 64)?;
        if !hashes.contains(&hash) {
            return Err(ReadError::Unavailable);
        }
        let path = trace["traceAddress"]
            .as_array()
            .ok_or(ReadError::Unavailable)?
            .iter()
            .map(|n| {
                n.as_u64()
                    .and_then(|i| usize::try_from(i).ok())
                    .ok_or(ReadError::Unavailable)
            })
            .collect::<Read<Vec<_>>>()?;
        if path.is_empty() && !roots.insert(hash.clone()) {
            return Err(ReadError::Unavailable);
        }
        if trace.get("error").is_some_and(|e| !e.is_null()) {
            failures.insert((hash.clone(), path.clone()));
        }
        calls.push((hash, path, trace));
    }
    if &roots != hashes {
        return Err(ReadError::Unavailable);
    }
    let mut rows = Vec::new();
    for (hash, path, trace) in calls {
        if path.is_empty() {
            continue;
        }
        let success =
            !(0..=path.len()).any(|n| failures.contains(&(hash.clone(), path[..n].to_vec())));
        let a = &trace["action"];
        let kind = a["callType"]
            .as_str()
            .or(trace["type"].as_str())
            .ok_or(ReadError::Unavailable)?
            .to_uppercase();
        let from = a
            .get("from")
            .or_else(|| a.get("address"))
            .ok_or(ReadError::Unavailable)?;
        let to = a
            .get("to")
            .or_else(|| a.get("refundAddress"))
            .or_else(|| trace["result"].get("address"))
            .filter(|v| !v.is_null())
            .map(|v| hex_id(v, 40))
            .transpose()?;
        let amount = a
            .get("value")
            .or_else(|| a.get("balance"))
            .map(decimal)
            .transpose()?
            .unwrap_or_else(|| "0".into());
        rows.push(json!({"hash":hash,"from":hex_id(from,40)?,"to":to,"type":kind,"value":amount,"traceAddress":trace_path(&path),"success":success}));
    }
    Ok(rows)
}

pub(super) async fn one(
    node: &Node,
    height: i64,
    expected: Option<&str>,
    db: &PgPool,
) -> Read<Vec<Value>> {
    let tag = format!("0x{height:x}");
    let header = node
        .rpc("eth_getBlockByNumber", json!([tag, false]))
        .await?;
    let hash = hex_id(&header["hash"], 64)?;
    if expected.is_some_and(|h| h != hash) || hex_i64(&header["number"])? != height {
        return Err(ReadError::Unavailable);
    }
    let hashes = header["transactions"]
        .as_array()
        .ok_or(ReadError::Unavailable)?
        .iter()
        .map(|h| hex_id(h, 64))
        .collect::<Read<Vec<_>>>()?;
    let mut rows = match node
        .rpc(
            "debug_traceBlockByHash",
            json!([hash,{"tracer":"callTracer","timeout":"2s"}]),
        )
        .await
    {
        Ok(response) => {
            let traces = response.as_array().ok_or(ReadError::Unavailable)?;
            if traces.len() != hashes.len() {
                return Err(ReadError::Unavailable);
            }
            let mut rows = Vec::new();
            for (trace, tx) in traces.iter().zip(&hashes) {
                if trace["txHash"].as_str().is_some() && hex_id(&trace["txHash"], 64)? != *tx {
                    return Err(ReadError::Unavailable);
                }
                if trace["result"]["type"].as_str().is_none() || trace["error"].as_str().is_some() {
                    return Err(ReadError::Unavailable);
                }
                children(&trace["result"], true, &mut Vec::new(), tx, &mut rows)?;
            }
            rows
        }
        Err(ReadError::Disabled) => {
            let response = node.rpc("trace_block", json!([tag])).await?;
            parity_items(
                response.as_array().ok_or(ReadError::Unavailable)?,
                &hashes.iter().cloned().collect(),
            )?
        }
        Err(e) => return Err(e),
    };
    let current = node
        .rpc("eth_getBlockByNumber", json!([tag, false]))
        .await?;
    if hex_id(&current["hash"], 64)? != hash {
        return Err(ReadError::Unavailable);
    }
    let indexed = if expected.is_some() {
        true
    } else {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM blocks WHERE number=$1 AND hash=$2)")
            .bind(height)
            .bind(&hash)
            .fetch_one(db)
            .await
            .map_err(|_| ReadError::Unavailable)?
    };
    let positions: HashMap<&str, usize> = hashes
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();
    rows.sort_by_key(|r| {
        std::cmp::Reverse(positions.get(r["hash"].as_str().unwrap_or("")).copied())
    });
    for row in &mut rows {
        let index = row["hash"]
            .as_str()
            .and_then(|hash| positions.get(hash))
            .ok_or(ReadError::Unavailable)?;
        row["transactionIndex"] = json!(index);
        row["blockNumber"] = json!(height);
        row["indexed"] = json!(indexed);
    }
    Ok(rows)
}

pub(super) async fn read(node: &Node, db: &PgPool, block: Option<i64>) -> Read<Rows> {
    let local: Vec<(i64, String)> = if block.is_some() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT number,hash FROM blocks WHERE transaction_count>0 ORDER BY number DESC LIMIT 12").fetch_all(db).await.map_err(|_|ReadError::Unavailable)?
    };
    let jobs: Vec<_> = if let Some(height) = block {
        vec![(height, None)]
    } else if local.is_empty() {
        let latest = node.rpc("eth_blockNumber", json!([])).await?;
        vec![(hex_i64(&latest)?, None)]
    } else {
        local
            .into_iter()
            .map(|(height, hash)| (height, Some(hash)))
            .collect()
    };
    let statement = if block.is_some() {
        "Nested EVM calls from the selected block. Failed parent frames mark their descendants as reverted."
    } else if jobs[0].1.is_some() {
        "Nested EVM calls from the latest 12 indexed blocks containing transactions. Select a block to inspect an earlier execution."
    } else {
        "The local index has no transaction-bearing blocks. Showing nested calls from the latest RPC block. Select a block to inspect history."
    };
    let mut rows = Rows::new("ready", statement);
    rows.from = jobs.last().map(|(h, _)| *h);
    rows.to = jobs.first().map(|(h, _)| *h);
    let mut tasks = stream::iter(jobs)
        .map(|(height, hash)| async move { one(node, height, hash.as_deref(), db).await })
        .buffered(3);
    while let Some(result) = tasks.next().await {
        rows.items.extend(result?);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parity_trace_cannot_mark_a_partially_traced_block_as_complete() {
        let hash = format!("0x{}", "1".repeat(64));
        let expected = HashSet::from([hash.clone()]);
        assert!(parity_items(&[], &expected).is_err());
        let root = json!({"type":"call","transactionHash":hash,"traceAddress":[]});
        assert!(
            parity_items(std::slice::from_ref(&root), &expected)
                .unwrap()
                .is_empty()
        );
        assert!(parity_items(&[root.clone(), root], &expected).is_err());
    }
    #[test]
    fn excludes_outer_call_and_propagates_reverts() {
        let account = "0x0000000000000000000000000000000000000001";
        let mut frame = json!({"from":account,"to":account,"type":"CALL","value":"0x2"});
        let leaf = frame.clone();
        frame["error"] = json!("execution reverted");
        frame["calls"] = json!([leaf]);
        let root = json!({"calls":[frame]});
        let mut rows = vec![];
        children(&root, true, &mut Vec::new(), "hash", &mut rows).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["success"], false);
        assert_eq!(rows[1]["traceAddress"], "0.0");
        assert_eq!(rows[0]["value"], "2");
    }
}
