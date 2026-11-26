use anyhow::{Context, Result, ensure};
use futures_util::{StreamExt, TryStreamExt, stream};
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::json;

use super::{Node, Receipt, Reply, RpcBlock, RpcError};

const REQUEST_BLOCKS: i64 = 256;
const MAX_BATCH_BYTES: usize = 16 * 1024 * 1024;

#[derive(Deserialize)]
struct BatchBlock {
    id: Option<i64>,
    result: Option<RpcBlock>,
    error: Option<RpcError>,
}

fn requests(start: i64, end: i64) -> Vec<serde_json::Value> {
    (start..=end)
        .map(|height| {
            json!({
                "jsonrpc":"2.0", "id":height, "method":"eth_getBlockByNumber",
                "params":[format!("0x{height:x}"),true]
            })
        })
        .collect()
}

fn size_or_batch_error(e: &RpcError) -> bool {
    // Invalid Request for nodes without batch support, and geth's batch/response limits.
    matches!(e.code, -32600 | -32005 | -32003 | -32000)
}

impl Node {
    /// None means the node needs a smaller request. Transport errors bubble up so the
    /// history worker retries its last committed cursor without flooding a failing node.
    async fn read_block_group(&self, start: i64, end: i64) -> Result<Option<Vec<RpcBlock>>> {
        let mut response = self
            .client
            .post(self.url.clone())
            .json(&requests(start, end))
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;
        if matches!(
            response.status(),
            StatusCode::PAYLOAD_TOO_LARGE | StatusCode::BAD_REQUEST
        ) {
            return Ok(None);
        }
        response
            .error_for_status_ref()
            .map_err(reqwest::Error::without_url)?;
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(reqwest::Error::without_url)?
        {
            if body.len().saturating_add(chunk.len()) > MAX_BATCH_BYTES {
                return Ok(None);
            }
            body.extend_from_slice(&chunk);
        }
        if body.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'[') {
            let reply: Reply<()> = serde_json::from_slice(&body)?;
            if reply.error.as_ref().is_some_and(size_or_batch_error) {
                return Ok(None);
            }
            anyhow::bail!("node returned an unexpected JSON-RPC batch response");
        }
        let mut replies: Vec<BatchBlock> = serde_json::from_slice(&body)?;
        if replies
            .iter()
            .any(|r| r.error.as_ref().is_some_and(size_or_batch_error))
        {
            return Ok(None);
        }
        ensure!(
            replies.len() == (end - start + 1) as usize,
            "incomplete history block batch"
        );
        replies.sort_unstable_by_key(|r| r.id);
        let mut blocks = Vec::with_capacity(replies.len());
        for (height, reply) in (start..=end).zip(replies) {
            ensure!(
                reply.id == Some(height),
                "duplicate or unknown history response ID"
            );
            if let Some(error) = reply.error {
                return Err(error).with_context(|| format!("fetch historical block {height}"));
            }
            let block = reply
                .result
                .with_context(|| format!("missing historical block {height}"))?;
            ensure!(
                block.number == height,
                "wrong block returned for history response ID"
            );
            blocks.push(block);
        }
        Ok(Some(blocks))
    }

    async fn history_group(&self, start: i64, end: i64) -> Result<Vec<(RpcBlock, Vec<Receipt>)>> {
        let mut pending = vec![(start, end)];
        let mut raw = Vec::with_capacity((end - start + 1) as usize);
        while let Some((lo, hi)) = pending.pop() {
            if lo == hi {
                let block = self
                    .call("eth_getBlockByNumber", json!([format!("0x{lo:x}"), true]))
                    .await?;
                raw.push((lo, block));
            } else if let Some(blocks) = self.read_block_group(lo, hi).await? {
                raw.extend((lo..=hi).zip(blocks));
            } else {
                let mid = lo + (hi - lo) / 2;
                pending.push((mid + 1, hi));
                pending.push((lo, mid));
            }
        }
        stream::iter(raw)
            .map(|(height, block)| async move {
                let block = self.complete_block(height, block).await?;
                let receipts = self
                    .receipts(&block)
                    .await
                    .with_context(|| format!("historical receipts at {height}"))?;
                Ok((block, receipts))
            })
            .buffered(4)
            .try_collect()
            .await
    }

    pub async fn history_batch(
        &self,
        start: i64,
        end: i64,
    ) -> Result<Vec<(RpcBlock, Vec<Receipt>)>> {
        ensure!(start >= 0 && end >= start, "invalid history range");
        let count = end - start;
        ensure!(count < 8192, "history range exceeds 8192 blocks");
        let groups = (0..=count / REQUEST_BLOCKS).map(|i| {
            let lo = start + i * REQUEST_BLOCKS;
            (lo, lo.saturating_add(REQUEST_BLOCKS - 1).min(end))
        });
        let mut result = Vec::with_capacity((count + 1) as usize);
        let mut responses = stream::iter(groups)
            .map(|(lo, hi)| self.history_group(lo, hi))
            .buffered(4);
        while let Some(group) = responses.try_next().await? {
            result.extend(group);
        }
        for pair in result.windows(2) {
            ensure!(
                pair[1].0.parent_hash.eq_ignore_ascii_case(&pair[0].0.hash),
                "inconsistent historical parent at {}",
                pair[1].0.number
            );
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::{Json, Router, routing::post};
    use serde_json::{Value, json};
    use tokio::net::TcpListener;

    use super::*;

    fn empty_block(id: i64) -> Value {
        json!({"number":format!("0x{id:x}"),"hash":format!("0x{:064x}",id+1),
            "parentHash":format!("0x{id:064x}"), "timestamp":"0x0",
            "miner":format!("0x{:040x}",0),"gasLimit":"0x1","gasUsed":"0x0","transactions":[]})
    }

    #[tokio::test]
    async fn splits_over_limit_batches_orders_replies_and_rejects_corrupt_ids() {
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let method = move |Json(payload): Json<Value>| {
            let seen = seen.clone();
            async move {
                seen.fetch_add(1, Ordering::Relaxed);
                let group = payload.as_array().expect("expected only block batches");
                if group.len() > 2 {
                    return Json(json!({"id":null,"error":{"code":-32000}}));
                }
                let rows = group
                    .iter()
                    .rev()
                    .map(|q| {
                        assert_eq!(q["method"], "eth_getBlockByNumber");
                        let height = q["id"].as_i64().unwrap();
                        let id = if height == 11 { 10 } else { height };
                        json!({"id":id,"result":empty_block(height)})
                    })
                    .collect::<Vec<_>>();
                Json(json!(rows))
            }
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let node = Node::new(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let task = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/", post(method)))
                .await
                .unwrap()
        });
        let blocks = node.history_batch(0, 3).await.unwrap();
        assert_eq!(
            blocks.iter().map(|(b, _)| b.number).collect::<Vec<_>>(),
            [0, 1, 2, 3]
        );
        assert!(blocks.iter().all(|(_, rs)| rs.is_empty()));
        assert_eq!(calls.load(Ordering::Relaxed), 3);
        assert!(node.history_batch(10, 11).await.is_err());
        task.abort();
    }
}
