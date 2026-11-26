use std::{collections::BTreeMap, time::Duration};

use alloy_primitives::{Address, B256};
use anyhow::{Result, ensure};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{rpc::Node, store};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ObservedHeader {
    #[serde(deserialize_with = "crate::rpc::quantity")]
    number: i64,
    hash: B256,
    parent_hash: B256,
    #[serde(deserialize_with = "crate::rpc::quantity")]
    timestamp: i64,
    miner: Address,
    transactions: Vec<B256>,
}

async fn sample(pool: &PgPool, node: &Node, start: i64, depth: i64) -> Result<()> {
    let height = node.height().await?;
    let known: BTreeMap<i64, String> = sqlx::query_as("SELECT number,hash FROM observed_heads")
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();
    let expected = known.last_key_value();
    if height < start || expected.is_some_and(|(&last, _)| height < last) {
        // A lagging upstream does not establish an alternate history.
        return Ok(());
    }
    let lowest = height.saturating_sub(depth - 1).max(start);
    let mut headers: Vec<ObservedHeader> = Vec::new();
    for number in (lowest..=height).rev() {
        if let Some(child) = headers.last()
            && known.get(&number) == Some(&child.parent_hash.to_string())
        {
            break;
        }
        let header = node.observed_header(number).await?;
        ensure!(header.number == number, "unexpected observed block height");
        if let Some(child) = headers.last() {
            ensure!(
                header.hash == child.parent_hash,
                "head changed during observation"
            );
        }
        if known.get(&number) == Some(&header.hash.to_string()) {
            break;
        }
        headers.push(header);
    }
    if headers.is_empty() {
        return Ok(());
    }
    if headers.iter().any(|h| known.contains_key(&h.number)) {
        let genesis: String =
            sqlx::query_scalar("SELECT value FROM explorer_meta WHERE key='genesis_hash'")
                .fetch_one(pool)
                .await?;
        ensure!(
            node.hash(0).await? == genesis,
            "RPC genesis changed during head observation"
        );
    }
    let mut db = store::writer(pool).await?;
    let current: Option<(i64, String)> =
        sqlx::query_as("SELECT number,hash FROM observed_heads ORDER BY number DESC LIMIT 1")
            .fetch_optional(&mut *db)
            .await?;
    if current.as_ref().map(|(n, h)| (n, h)) != expected {
        return Ok(());
    }
    for h in &headers {
        sqlx::query(
            "INSERT INTO forked_blocks(hash,number,parent_hash,timestamp,miner,transaction_count)
            SELECT hash,number,parent_hash,timestamp,miner,transaction_count FROM observed_heads
            WHERE number=$1 AND hash<>$2 ON CONFLICT (hash) DO NOTHING",
        )
        .bind(h.number)
        .bind(h.hash.to_string())
        .execute(&mut *db)
        .await?;
        sqlx::query(
            "INSERT INTO observed_heads(number,hash,parent_hash,timestamp,miner,transaction_count)
            VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT (number) DO UPDATE SET
            hash=EXCLUDED.hash,parent_hash=EXCLUDED.parent_hash,timestamp=EXCLUDED.timestamp,
            miner=EXCLUDED.miner,transaction_count=EXCLUDED.transaction_count",
        )
        .bind(h.number)
        .bind(h.hash.to_string())
        .bind(h.parent_hash.to_string())
        .bind(h.timestamp)
        .bind(format!("{:#x}", h.miner))
        .bind(h.transactions.len() as i64)
        .execute(&mut *db)
        .await?;
    }
    sqlx::query("DELETE FROM observed_heads WHERE number<$1")
        .bind(lowest)
        .execute(&mut *db)
        .await?;
    db.commit().await?;
    Ok(())
}

pub(super) async fn run(
    pool: &PgPool,
    node: &Node,
    start: i64,
    confirmations: i64,
    interval: Duration,
) {
    let depth = confirmations.saturating_add(2).clamp(4, 32);
    loop {
        if let Err(err) = sample(pool, node, start, depth).await {
            tracing::warn!("head monitoring interrupted: {err:#}");
        }
        tokio::time::sleep(interval).await;
    }
}
