#[path = "indexer/archive.rs"]
mod archive;
#[path = "indexer/events.rs"]
mod events;
#[path = "indexer/head_watch.rs"]
mod head_watch;
#[path = "indexer/history.rs"]
mod history;
#[path = "indexer/more_events.rs"]
mod more_events;
#[path = "indexer/protocol.rs"]
mod protocol;
#[path = "indexer/rpc.rs"]
mod rpc;
#[path = "indexer/store.rs"]
mod store;
#[path = "indexer/token_store.rs"]
mod token_store;

use std::{env, time::Duration};

use anyhow::{Context, Result, ensure};
use rpc::Node;
use sqlx::PgPool;
use store::Tip;
use tokio::time::sleep;

fn setting(key: &str) -> Result<Option<i64>> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => {
            let value = value
                .parse::<i64>()
                .with_context(|| format!("{key} must be a nonnegative integer"))?;
            ensure!(value >= 0, "{key} must be nonnegative");
            Ok(Some(value))
        }
        Err(env::VarError::NotUnicode(_)) => anyhow::bail!("{key} must be valid UTF-8"),
        _ => Ok(None),
    }
}

async fn repair_fork(
    pool: &PgPool,
    node: &Node,
    genesis: &str,
    start: i64,
    tip: &Tip,
) -> Result<()> {
    ensure!(
        node.hash(0).await? == genesis,
        "node genesis changed; refusing to replace indexed history"
    );
    // Forked headers form a suffix of the contiguous stored chain. Find the
    // first orphan using logarithmically many canonical-header requests.
    let (mut low, mut high) = (start, tip.0);
    while low < high {
        let mid = low + (high - low) / 2;
        let stored: Option<String> =
            sqlx::query_scalar("SELECT hash FROM blocks WHERE number = $1")
                .bind(mid)
                .fetch_optional(pool)
                .await?;
        if stored.as_deref() == Some(node.hash(mid).await?.as_str()) {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    store::discard_fork(pool, tip, low, start).await
}

async fn sync(pool: &PgPool, node: &Node, genesis: &str, confirmations: i64) -> Result<()> {
    let start = history::live_start(pool).await?;
    let head = node.height().await?;
    let target = head - confirmations;
    let mut tip = store::tip_from(&mut *pool.acquire().await?, start).await?;
    if let Some(ref last) = tip {
        // A lagging upstream must not cause deletion of already indexed data.
        if last.0 > head {
            return Ok(());
        }
        if last.1 != node.hash(last.0).await? {
            repair_fork(pool, node, genesis, start, last).await?;
            return Ok(());
        }
    }

    let next = match tip.as_ref() {
        Some((height, _)) => height.checked_add(1).context("block height overflow")?,
        None => start,
    };
    for height in next..=target {
        let block = node.block(height).await?;
        if let Some((_, parent)) = &tip {
            ensure!(
                block.parent_hash.eq_ignore_ascii_case(parent),
                "chain changed while fetching block {height}"
            );
        }
        let receipts = node
            .receipts(&block)
            .await
            .with_context(|| format!("receipts at block {height}"))?;
        if !store::append(pool, tip.as_ref(), &block, &receipts, start).await? {
            return Ok(());
        }
        tracing::info!(height, transactions = receipts.len(), "indexed block");
        tip = Some((height, block.hash.to_ascii_lowercase()));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let chain_id = setting("CHAIN_ID")?.unwrap_or(1);
    let confirmations = setting("CONFIRMATIONS")?.unwrap_or(6);
    let requested_start = setting("START_BLOCK")?;
    let poll_seconds = setting("POLL_INTERVAL_SECS")?.unwrap_or(5);
    ensure!(
        poll_seconds > 0,
        "POLL_INTERVAL_SECS must be greater than zero"
    );
    let interval = Duration::from_secs(poll_seconds as u64);
    let node = Node::new(&env::var("RPC_URL").context("set RPC_URL")?)?;
    let pool = popcatscan::connect(&env::var("DATABASE_URL").context("set DATABASE_URL")?).await?;

    let (remote_id, genesis, head) = loop {
        match tokio::try_join!(node.chain_id(), node.hash(0), node.height()) {
            Ok(identity) => break identity,
            Err(error) => {
                tracing::warn!("waiting for the RPC node: {error:#}");
                sleep(interval).await;
            }
        }
    };
    ensure!(
        chain_id == remote_id,
        "configured chain ID {chain_id} does not match RPC chain ID {remote_id}"
    );
    let start = store::initialize(
        &pool,
        chain_id,
        &genesis,
        requested_start.unwrap_or((head - confirmations).max(0)),
    )
    .await?;
    tracing::info!(chain_id, start, confirmations, "indexer ready");
    let follow_chain = async {
        loop {
            if let Err(error) = sync(&pool, &node, &genesis, confirmations).await {
                tracing::warn!("sync interrupted; retrying: {error:#}");
            }
            sleep(interval).await;
        }
    };
    let fill_history = async {
        loop {
            if let Err(error) = token_store::backfill(&pool, &node).await {
                tracing::warn!("token backfill interrupted: {error:#}");
            }
            sleep(interval).await;
        }
    };
    let update_metadata = async {
        loop {
            if let Err(error) = token_store::refresh_metadata(&pool, &node).await {
                tracing::warn!("metadata update interrupted: {error:#}");
            }
            sleep(interval).await;
        }
    };
    let fill_protocol_history = async {
        loop {
            match protocol::backfill(&pool, &node).await {
                Ok(true) => sleep(Duration::from_millis(100)).await,
                Ok(false) => sleep(interval).await,
                Err(error) => {
                    tracing::warn!("protocol backfill interrupted: {error:#}");
                    sleep(interval).await;
                }
            }
        }
    };
    let fill_more_events = async {
        loop {
            match more_events::backfill(&pool, &node).await {
                Ok(true) => sleep(Duration::from_millis(50)).await,
                Ok(false) => sleep(interval).await,
                Err(error) => {
                    tracing::warn!("event log backfill interrupted: {error:#}");
                    sleep(interval).await;
                }
            }
        }
    };
    tokio::join!(
        fill_more_events,
        follow_chain,
        fill_history,
        update_metadata,
        fill_protocol_history,
        head_watch::run(&pool, &node, start, confirmations, interval),
        history::run(&pool, &node, &genesis, requested_start, interval)
    );
    Ok(())
}
