use crate::{
    archive::Archive,
    rpc::{Node, Receipt, RpcBlock},
    store,
};
use anyhow::{Context, Result, ensure};
use futures_util::{StreamExt, stream};
use sqlx::PgPool;
use std::time::Duration;
use tokio::time::sleep;

const BATCH: i64 = 4096;

pub(super) async fn live_start(pool: &PgPool) -> Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT value::bigint FROM explorer_meta WHERE key='start_block'")
            .fetch_one(pool)
            .await?,
    )
}

async fn requested_range(pool: &PgPool, requested: Option<i64>) -> Result<Option<(i64, i64)>> {
    let mut db = store::writer(pool).await?;
    let (anchor, lower, boundary): (i64, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT (SELECT value::bigint FROM explorer_meta WHERE key='start_block'),
                (SELECT value::bigint FROM explorer_meta WHERE key='history_from'),
                (SELECT value::bigint FROM explorer_meta WHERE key='history_until')",
    )
    .fetch_one(&mut *db)
    .await?;
    let range = match (lower, boundary) {
        (Some(lower), Some(boundary)) => {
            ensure!(
                lower < boundary && boundary == anchor,
                "invalid stored historical range"
            );
            Some((lower, boundary))
        }
        (None, None) => {
            if let Some(lower) = requested.filter(|n| *n < anchor) {
                sqlx::query("INSERT INTO explorer_meta(key,value) VALUES ('history_from',$1),('history_until',$2)")
                .bind(lower.to_string()).bind(anchor.to_string()).execute(&mut *db).await?;
                tracing::info!(lower, until = anchor, "extending indexed history");
                Some((lower, anchor))
            } else {
                None
            }
        }
        _ => anyhow::bail!("incomplete historical range metadata"),
    };
    db.commit().await?;
    Ok(range)
}

async fn prefix(pool: &PgPool, lower: i64, until: i64) -> Result<Option<store::Tip>> {
    Ok(sqlx::query_as("SELECT number,hash FROM blocks WHERE number >= $1 AND number < $2 ORDER BY number DESC LIMIT 1")
        .bind(lower).bind(until).fetch_optional(pool).await?)
}

// Only the independently collected prefix is rewound here. The live follower owns the suffix.
async fn repair_prefix(
    pool: &PgPool,
    node: &Node,
    genesis: &str,
    lower: i64,
    until: i64,
    tip: &store::Tip,
) -> Result<()> {
    ensure!(
        node.hash(0).await? == genesis,
        "RPC genesis changed while repairing historical blocks"
    );
    let (mut first, mut last) = (lower, tip.0);
    while first < last {
        let mid = first + (last - first) / 2;
        let hash: String = sqlx::query_scalar("SELECT hash FROM blocks WHERE number=$1")
            .bind(mid)
            .fetch_one(pool)
            .await?;
        if node.hash(mid).await? == hash {
            first = mid + 1;
        } else {
            last = mid;
        }
    }
    let mut db = store::writer(pool).await?;
    let current: Option<store::Tip>=sqlx::query_as("SELECT number,hash FROM blocks WHERE number >= $1 AND number < $2 ORDER BY number DESC LIMIT 1")
        .bind(lower).bind(until).fetch_optional(&mut *db).await?;
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM explorer_meta WHERE key='history_until' AND value=$1)",
    )
    .bind(until.to_string())
    .fetch_one(&mut *db)
    .await?;
    if active && current.as_ref() == Some(tip) {
        sqlx::query("INSERT INTO forked_blocks(hash,number,parent_hash,timestamp,miner,transaction_count)
            SELECT hash,number,parent_hash,timestamp,miner,transaction_count FROM blocks WHERE number >= $1 AND number < $2
            ON CONFLICT(hash) DO NOTHING").bind(first).bind(until).execute(&mut *db).await?;
        sqlx::query("DELETE FROM blocks WHERE number >= $1 AND number < $2")
            .bind(first)
            .bind(until)
            .execute(&mut *db)
            .await?;
        sqlx::query("DELETE FROM tokens t WHERE NOT EXISTS(SELECT FROM token_transfers e WHERE e.contract_address=t.address)")
            .execute(&mut *db).await?;
        tracing::warn!(
            first,
            until,
            "reconciling historical prefix after chain reorganization"
        );
    }
    db.commit().await?;
    Ok(())
}

async fn read_batch(
    archive: Option<&Archive>,
    node: &Node,
    first: i64,
    last: i64,
) -> Result<Vec<(RpcBlock, Vec<Receipt>)>> {
    let anchor = node.hash(last).await?;
    if let Some(archive) = archive {
        match archive.history_batch(node, first, last).await {
            Ok(blocks)
                if blocks
                    .last()
                    .is_some_and(|(b, _)| b.hash.eq_ignore_ascii_case(&anchor)) =>
            {
                return Ok(blocks);
            }
            Ok(_) => tracing::warn!(
                first,
                last,
                "archive differs from RPC, reading canonical blocks from node"
            ),
            Err(e) => tracing::warn!(first, last, "archive range unavailable, using RPC: {e:#}"),
        }
    }
    let blocks = node.history_batch(first, last).await?;
    ensure!(
        blocks
            .last()
            .is_some_and(|(b, _)| b.hash.eq_ignore_ascii_case(&anchor)),
        "canonical branch changed during historical read"
    );
    Ok(blocks)
}

async fn fill(
    pool: &PgPool,
    node: &Node,
    archive: Option<&Archive>,
    genesis: &str,
    lower: i64,
    until: i64,
) -> Result<()> {
    let tip = prefix(pool, lower, until).await?;
    if let Some(tip) = tip.as_ref()
        && node.hash(tip.0).await? != tip.1
    {
        repair_prefix(pool, node, genesis, lower, until, tip).await?;
        return Ok(());
    }
    let first = tip.map_or(lower, |t| t.0 + 1);
    let mut batches = stream::iter((first..until).step_by(BATCH as usize))
        .map(|start| async move {
            let last = start.saturating_add(BATCH - 1).min(until - 1);
            read_batch(archive, node, start, last)
                .await
                .with_context(|| format!("historical blocks {start}–{last}"))
        })
        .buffered(2);
    while let Some(result) = batches.next().await {
        let blocks = result?;
        if !store::save_history(pool, lower, until, &blocks).await? {
            return Ok(());
        }
        if let Some((last, _)) = blocks.last()
            && (last.number / BATCH) % 32 == 0
        {
            tracing::info!(height = last.number, until, "committed historical blocks");
        }
    }
    let mut db = store::writer(pool).await?;
    // Both canonical ranges must exist, be complete and connect before switching the live anchor.
    let joined: bool = sqlx::query_scalar(
        "SELECT EXISTS(
        SELECT FROM blocks l JOIN blocks r ON r.number=l.number+1 AND r.parent_hash=l.hash
        WHERE l.number=$1-1 AND r.number=$1::bigint)
        AND (SELECT count(*) FROM blocks WHERE number >= $2 AND number < $1)=$1-$2
        AND EXISTS(SELECT FROM explorer_meta WHERE key='history_until' AND value=$3)",
    )
    .bind(until)
    .bind(lower)
    .bind(until.to_string())
    .fetch_one(&mut *db)
    .await?;
    ensure!(
        joined,
        "historical range has not yet joined canonical live blocks"
    );
    sqlx::query("UPDATE explorer_meta SET value=$1 WHERE key='start_block'")
        .bind(lower.to_string())
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM explorer_meta WHERE key IN ('history_from','history_until')")
        .execute(&mut *db)
        .await?;
    db.commit().await?;
    tracing::info!(lower, until, "historical import complete");
    Ok(())
}

pub(super) async fn run(
    pool: &PgPool,
    node: &Node,
    genesis: &str,
    requested: Option<i64>,
    interval: Duration,
) {
    let archive = std::env::var("HISTORY_ARCHIVE")
        .ok()
        .filter(|s| !s.is_empty())
        .and_then(|path| match Archive::open(std::path::Path::new(&path)) {
            Ok(reader) => Some(reader),
            Err(e) => {
                tracing::warn!("cannot open historical archive; using RPC: {e:#}");
                None
            }
        });
    loop {
        match requested_range(pool, requested).await {
            Ok(Some((lower, until))) => {
                if let Err(e) = fill(pool, node, archive.as_ref(), genesis, lower, until).await {
                    tracing::warn!("historical import interrupted; retrying: {e:#}");
                    sleep(interval).await;
                }
            }
            Ok(None) => return,
            Err(e) => {
                tracing::warn!("historical range unavailable: {e:#}");
                sleep(interval).await;
            }
        }
    }
}
