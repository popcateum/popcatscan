use std::time::Duration;

use futures_util::{StreamExt, stream};
use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use tokio::time::sleep;

use super::{NODE, Node, ReadError, traces};
use crate::api::Config;

const PARALLEL_BLOCKS: i64 = 2;

#[derive(FromRow)]
struct Job {
    block_number: i64,
    block_hash: String,
    attempts: i32,
}

pub(crate) fn start(cfg: &Config) {
    let Some(node) = NODE.as_ref() else { return };
    let cfg = cfg.clone();
    tokio::spawn(async move {
        loop {
            let delay = match batch(node, &cfg).await {
                Ok(delay) => delay,
                Err(error) => {
                    tracing::warn!(%error, "wallet trace index could not update its queue");
                    Duration::from_secs(10)
                }
            };
            sleep(delay).await;
        }
    });
}

async fn batch(node: &Node, cfg: &Config) -> sqlx::Result<Duration> {
    // Metadata may appear after the API starts on a fresh installation.
    let ready: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
            AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)
            AND EXISTS(SELECT FROM wallet_trace_blocks WHERE NOT complete AND retry_at<=now())",
    )
    .bind(cfg.chain_id.to_string())
    .fetch_one(&cfg.db)
    .await?;
    if !ready {
        return Ok(Duration::from_secs(5));
    }
    if node.check_chain(cfg.chain_id).await.is_err() {
        tracing::warn!("wallet trace index could not verify the configured chain");
        return Ok(Duration::from_secs(30));
    }
    // Each claim commits before any RPC. A crashed API leaves a short lease,
    // and other replicas can claim different rows without waiting for this one.
    let jobs: Vec<Job> = sqlx::query_as(
        "WITH due AS (
           SELECT block_number FROM wallet_trace_blocks WHERE NOT complete AND retry_at<=now()
           ORDER BY retry_at, block_number DESC LIMIT $1 FOR UPDATE SKIP LOCKED
         ) UPDATE wallet_trace_blocks w SET attempts=attempts+1, retry_at=now()+interval '30 seconds'
           FROM due WHERE w.block_number=due.block_number
           RETURNING w.block_number,w.block_hash,w.attempts",
    )
    .bind(PARALLEL_BLOCKS)
    .fetch_all(&cfg.db)
    .await?;
    let mut results = stream::iter(jobs)
        .map(|job| process(node, &cfg.db, job))
        .buffer_unordered(PARALLEL_BLOCKS as usize);
    let mut delay = Duration::ZERO;
    while let Some(result) = results.next().await {
        match result? {
            Some(ReadError::Disabled) => delay = Duration::from_secs(60),
            Some(ReadError::Unavailable) => delay = delay.max(Duration::from_millis(100)),
            None => {}
        }
    }
    Ok(delay)
}

async fn process(node: &Node, db: &PgPool, job: Job) -> sqlx::Result<Option<ReadError>> {
    match traces::one(node, job.block_number, Some(&job.block_hash), db).await {
        Ok(calls) => {
            complete(db, &job, &calls).await?;
            Ok(None)
        }
        Err(error) => {
            let delay_secs = (5_i32 << job.attempts.clamp(0, 9)).min(1800);
            tracing::debug!(
                block = job.block_number,
                ?error,
                delay_secs,
                "retrying wallet trace"
            );
            sqlx::query(
                "UPDATE wallet_trace_blocks SET retry_at=now()+$4*interval '1 second'
                 WHERE block_number=$1 AND block_hash=$2 AND attempts=$3 AND NOT complete",
            )
            .bind(job.block_number)
            .bind(&job.block_hash)
            .bind(job.attempts)
            .bind(f64::from(delay_secs))
            .execute(db)
            .await?;
            Ok(Some(error))
        }
    }
}

async fn complete(db: &PgPool, job: &Job, calls: &[Value]) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    // The lease token and canonical hash prevent a stale result from writing
    // after a reorg or after another process has reclaimed the job.
    let changed = sqlx::query(
        "UPDATE wallet_trace_blocks SET complete=true,retry_at='infinity'
         WHERE block_number=$1 AND block_hash=$2 AND attempts=$3 AND NOT complete",
    )
    .bind(job.block_number)
    .bind(&job.block_hash)
    .bind(job.attempts)
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() != 0 && !calls.is_empty() {
        sqlx::query(
            "INSERT INTO wallet_internal_calls (block_number,position,data)
             SELECT $1,(ordinality-1)::integer,value
             FROM jsonb_array_elements($2) WITH ORDINALITY",
        )
        .bind(job.block_number)
        .bind(Json(calls))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}
