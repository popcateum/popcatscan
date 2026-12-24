use std::collections::HashMap;

use anyhow::{Result, ensure};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, Transaction};

use crate::rpc::{Receipt, RpcBlock};

#[path = "store_history.rs"]
mod history;
pub use history::save_history;

pub type Tip = (i64, String);

// Re-read the tip after obtaining this lock. Another indexer can advance or
// repair the chain while this one is fetching receipts outside the transaction.
pub(super) async fn writer(pool: &PgPool) -> Result<Transaction<'_, Postgres>> {
    let mut db = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(1346589528)")
        .execute(&mut *db)
        .await?;
    Ok(db)
}

pub async fn initialize(pool: &PgPool, chain_id: i64, genesis: &str, start: i64) -> Result<i64> {
    let mut db = writer(pool).await?;
    // The sample-data loader can also claim an empty database.
    sqlx::query("LOCK TABLE explorer_meta IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *db)
        .await?;
    let meta: HashMap<String, String> =
        sqlx::query_as::<_, (String, String)>("SELECT key,value FROM explorer_meta")
            .fetch_all(&mut *db)
            .await?
            .into_iter()
            .collect();
    ensure!(
        meta.get("data_mode").is_none_or(|mode| mode == "live"),
        "indexer requires a live database; configure a separate database for the sample dataset"
    );
    let chain_id = chain_id.to_string();
    ensure!(
        meta.get("chain_id").is_none_or(|id| id == &chain_id),
        "database belongs to a different chain ID"
    );
    ensure!(
        meta.get("genesis_hash").is_none_or(|hash| hash == genesis),
        "database belongs to a different genesis block"
    );
    if !meta.contains_key("genesis_hash") {
        ensure!(
            tip(&mut db).await?.is_none(),
            "cannot establish chain identity for a populated database"
        );
    }
    let start = match meta.get("start_block") {
        Some(stored) => stored.parse::<i64>()?,
        None => start,
    };
    let start_string = start.to_string();
    for (key, value) in [
        ("data_mode", "live"),
        ("chain_id", &chain_id),
        ("genesis_hash", genesis),
        ("start_block", &start_string),
    ] {
        sqlx::query(
            "INSERT INTO explorer_meta (key,value) VALUES ($1,$2) ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(value)
        .execute(&mut *db)
        .await?;
    }
    db.commit().await?;
    Ok(start)
}

pub async fn tip(db: &mut PgConnection) -> Result<Option<Tip>> {
    Ok(
        sqlx::query_as("SELECT number, hash FROM blocks ORDER BY number DESC LIMIT 1")
            .fetch_optional(db)
            .await?,
    )
}

pub async fn tip_from(db: &mut PgConnection, start: i64) -> Result<Option<Tip>> {
    Ok(sqlx::query_as(
        "SELECT number,hash FROM blocks WHERE number >= $1 ORDER BY number DESC LIMIT 1",
    )
    .bind(start)
    .fetch_optional(db)
    .await?)
}

pub async fn discard_fork(
    pool: &PgPool,
    expected: &Tip,
    first_orphan: i64,
    start: i64,
) -> Result<()> {
    let mut db = writer(pool).await?;
    if tip_from(&mut db, start).await?.as_ref() == Some(expected) {
        sqlx::query(
            "INSERT INTO forked_blocks(hash,number,parent_hash,timestamp,miner,transaction_count)
             SELECT hash,number,parent_hash,timestamp,miner,transaction_count FROM blocks WHERE number >= $1
             ON CONFLICT (hash) DO UPDATE SET observed_at=now()",
        )
        .bind(first_orphan)
        .execute(&mut *db)
        .await?;
        sqlx::query("DELETE FROM blocks WHERE number >= $1")
            .bind(first_orphan)
            .execute(&mut *db)
            .await?;
        // A contract first observed on the orphaned branch may be redeployed
        // at the same address with a different standard or metadata.
        sqlx::query(
            "DELETE FROM tokens t WHERE NOT EXISTS
            (SELECT 1 FROM token_transfers e WHERE e.contract_address=t.address)",
        )
        .execute(&mut *db)
        .await?;
        tracing::warn!(
            first_orphan,
            former_tip = expected.0,
            "discarded orphaned blocks and their transactions"
        );
    }
    db.commit().await?;
    Ok(())
}

pub async fn append(
    pool: &PgPool,
    expected: Option<&Tip>,
    block: &RpcBlock,
    receipts: &[Receipt],
    start: i64,
) -> Result<bool> {
    let mut db = writer(pool).await?;
    if tip_from(&mut db, start).await?.as_ref() != expected {
        return Ok(false);
    }

    sqlx::query("INSERT INTO blocks (number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,transaction_count,base_fee_per_gas,slot_number,block_access_list_hash)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9::text::numeric,$10,$11)")
        .bind(block.number).bind(block.hash.to_ascii_lowercase()).bind(block.parent_hash.to_ascii_lowercase())
        .bind(block.timestamp).bind(block.miner.to_ascii_lowercase()).bind(block.gas_used).bind(block.gas_limit)
        .bind(block.transactions.len() as i64).bind(&block.base_fee_per_gas)
        .bind(block.slot_number.map(i64::try_from).transpose()?)
        .bind(block.block_access_list_hash.map(|h|h.to_string())).execute(&mut *db).await?;

    save_details(&mut db, block, receipts).await?;
    db.commit().await?;
    Ok(true)
}

async fn save_details(db: &mut PgConnection, block: &RpcBlock, receipts: &[Receipt]) -> Result<()> {
    for (txs, results) in block.transactions.chunks(100).zip(receipts.chunks(100)) {
        let mut insert = QueryBuilder::<Postgres>::new(
            "INSERT INTO transactions (hash,block_number,transaction_index,from_address,to_address,value,gas_price,gas,status,gas_used,input) ",
        );
        insert.push_values(txs.iter().zip(results), |mut row, (tx, receipt)| {
            row.push_bind(tx.hash.to_ascii_lowercase())
                .push_bind(block.number)
                .push_bind(tx.transaction_index)
                .push_bind(tx.from.to_ascii_lowercase())
                .push_bind(tx.to.as_ref().map(|address| address.to_ascii_lowercase()))
                .push_bind(&tx.value)
                .push_unseparated("::text::numeric")
                .push_bind(
                    receipt
                        .effective_gas_price
                        .as_ref()
                        .or(tx.gas_price.as_ref()),
                )
                .push_unseparated("::text::numeric")
                .push_bind(tx.gas)
                .push_bind(receipt.status)
                .push_bind(receipt.gas_used)
                .push_bind(tx.input.to_ascii_lowercase());
        });
        insert.build().execute(&mut *db).await?;
    }
    crate::token_store::save(db, block.number, receipts).await?;
    crate::protocol::save(db, block, receipts).await?;
    Ok(())
}

// Backfill just the new fields. Read outside the writer lock and only apply a
// result to the exact canonical hash seen when this job was selected.
pub async fn repair_headers(pool: &PgPool, node: &crate::rpc::Node) {
    use tokio::time::{Duration, sleep};
    loop {
        match repair_batch(pool, node).await {
            Ok(false) => return,
            Ok(true) => sleep(Duration::from_millis(150)).await,
            Err(e) => {
                tracing::warn!("Amsterdam header repair deferred: {e:#}");
                sleep(Duration::from_secs(30)).await;
            }
        }
    }
}

async fn repair_batch(pool: &PgPool, node: &crate::rpc::Node) -> Result<bool> {
    use futures_util::{StreamExt, stream};
    let rows: Vec<Tip> = sqlx::query_as(
        "SELECT b.number,b.hash FROM amsterdam_header_queue q
        JOIN blocks b ON b.number=q.block_number WHERE retry_at<=now()
        ORDER BY retry_at,block_number DESC LIMIT 16",
    )
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        if !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT FROM amsterdam_header_queue)")
            .fetch_one(pool)
            .await?
        {
            return Ok(false);
        }
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        return Ok(true);
    }
    let mut reads = stream::iter(rows)
        .map(|(n, h)| async move {
            let fields = node.amsterdam_fields(n, &h).await;
            (n, h, fields)
        })
        .buffer_unordered(3);
    while let Some((n, hash, fields)) = reads.next().await {
        match fields {
            Ok((slot, root)) => {
                sqlx::query("WITH updated AS (
                    UPDATE blocks SET slot_number=$3, block_access_list_hash=$4
                    WHERE number=$1 AND hash=$2 RETURNING number
                ) DELETE FROM amsterdam_header_queue WHERE block_number IN (SELECT number FROM updated)")
                    .bind(n).bind(&hash).bind(slot).bind(root).execute(pool).await?;
            }
            Err(error) => {
                tracing::warn!(height = n, "Header repair deferred: {error:#}");
                sqlx::query("UPDATE amsterdam_header_queue SET retry_at=now()+interval '5 minutes' WHERE block_number=$1")
                    .bind(n).execute(pool).await?;
            }
        }
    }
    Ok(true)
}
