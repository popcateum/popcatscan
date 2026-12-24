use anyhow::{Result, ensure};
use sqlx::{PgConnection, PgPool};

use super::{Tip, save_details, writer};
use crate::rpc::{Receipt, RpcBlock};

type BatchItem = (RpcBlock, Vec<Receipt>);

/// Insert a contiguous prefix below the height where the original index starts.
/// The advisory lock ties the expected parent check to the full database write.
/// False means a competing writer or fork repair changed the relevant range.
pub async fn save_history(
    pool: &PgPool,
    lower: i64,
    boundary: i64,
    blocks: &[BatchItem],
) -> Result<bool> {
    let Some((first, _)) = blocks.first() else {
        return Ok(false);
    };
    let last = &blocks.last().expect("nonempty batch").0;
    ensure!(
        first.number >= lower && last.number < boundary,
        "historical batch outside its range"
    );
    for adjacent in blocks.windows(2) {
        let parent = &adjacent[0].0;
        let child = &adjacent[1].0;
        ensure!(
            parent.number.checked_add(1) == Some(child.number)
                && child.parent_hash.eq_ignore_ascii_case(&parent.hash),
            "historical parent mismatch at block {}",
            child.number
        );
    }
    for (block, receipts) in blocks {
        ensure!(
            block.transactions.len() == receipts.len()
                && block
                    .transactions
                    .iter()
                    .zip(receipts)
                    .all(|(t, r)| t.hash.eq_ignore_ascii_case(&r.transaction_hash)),
            "incomplete or misplaced receipts at block {}",
            block.number
        );
        ensure!(
            block.withdrawals_root.is_none() || block.withdrawals.is_some(),
            "missing withdrawals at block {}",
            block.number
        );
    }

    let mut db = writer(pool).await?;
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM explorer_meta WHERE key='history_from' AND value=$1)
             AND EXISTS(SELECT FROM explorer_meta WHERE key='history_until' AND value=$2)",
    )
    .bind(lower.to_string())
    .bind(boundary.to_string())
    .fetch_one(&mut *db)
    .await?;
    if !active {
        return Ok(false);
    }
    let previous: Option<Tip> = sqlx::query_as(
        "SELECT number,hash FROM blocks WHERE number >= $1 AND number < $2 ORDER BY number DESC LIMIT 1",
    ).bind(lower).bind(boundary).fetch_optional(&mut *db).await?;
    if let Some((number, hash)) = previous {
        if number.checked_add(1) != Some(first.number) {
            return Ok(false);
        }
        ensure!(
            first.parent_hash.eq_ignore_ascii_case(&hash),
            "historical parent mismatch at block {}",
            first.number
        );
    } else {
        ensure!(
            first.number == lower,
            "prefix must start at requested height"
        );
        if lower == 0 {
            let genesis: String =
                sqlx::query_scalar("SELECT value FROM explorer_meta WHERE key='genesis_hash'")
                    .fetch_one(&mut *db)
                    .await?;
            ensure!(
                first.hash.eq_ignore_ascii_case(&genesis),
                "genesis hash mismatch"
            );
        }
    }
    if last.number == boundary - 1 {
        let suffix_parent: Option<String> =
            sqlx::query_scalar("SELECT parent_hash FROM blocks WHERE number=$1")
                .bind(boundary)
                .fetch_optional(&mut *db)
                .await?;
        let Some(parent) = suffix_parent else {
            return Ok(false);
        };
        ensure!(
            last.hash.eq_ignore_ascii_case(&parent),
            "historical batch and live suffix disagree at block {boundary}"
        );
    }
    // The history writer explicitly covers every receipt and protocol record
    // in this transaction; the trigger still marks transaction-free blocks.
    sqlx::query("SET LOCAL popcatscan.complete_history = 'on'")
        .execute(&mut *db)
        .await?;
    insert_headers(&mut db, blocks).await?;
    // Sparse PoW chains can have hundreds of thousands of uncle-only blocks.
    // Persist these and validator withdrawals with one insert for the whole batch.
    save_empty_block_events(&mut db, blocks).await?;
    for (block, receipts) in blocks {
        if !receipts.is_empty() {
            save_details(&mut db, block, receipts).await?;
        }
    }
    db.commit().await?;
    Ok(true)
}

async fn save_empty_block_events(db: &mut PgConnection, blocks: &[BatchItem]) -> Result<()> {
    let mut kinds = Vec::new();
    let mut heights = Vec::new();
    let mut positions = Vec::new();
    let mut payloads = Vec::new();
    for (block, receipts) in blocks {
        if receipts.is_empty() {
            for (index, (kind, data)) in crate::protocol::header_entries(block)?
                .into_iter()
                .enumerate()
            {
                kinds.push(kind);
                heights.push(block.number);
                positions.push(index as i64);
                payloads.push(data.to_string());
            }
        }
    }
    if !heights.is_empty() {
        sqlx::query("INSERT INTO blockchain_entries(kind,block_number,position,data)
            SELECT kind,height,pos,data::jsonb FROM unnest($1::text[],$2::bigint[],$3::bigint[],$4::text[])
            AS records(kind,height,pos,data)")
            .bind(kinds).bind(heights).bind(positions).bind(payloads).execute(db).await?;
    }
    Ok(())
}

// Parallel arrays keep the prepared INSERT identical across batches, with no
// per-header database round trips or bind-parameter limit for large batches.
async fn insert_headers(db: &mut PgConnection, blocks: &[BatchItem]) -> Result<()> {
    let mut numbers = Vec::with_capacity(blocks.len());
    let mut hashes = Vec::with_capacity(blocks.len());
    let mut parents = Vec::with_capacity(blocks.len());
    let mut times = Vec::with_capacity(blocks.len());
    let mut miners = Vec::with_capacity(blocks.len());
    let mut gas_used = Vec::with_capacity(blocks.len());
    let mut gas_limits = Vec::with_capacity(blocks.len());
    let mut tx_counts = Vec::with_capacity(blocks.len());
    let mut base_fees = Vec::with_capacity(blocks.len());
    let mut withdrawals = Vec::with_capacity(blocks.len());
    let mut slots = Vec::with_capacity(blocks.len());
    let mut access_hashes = Vec::with_capacity(blocks.len());
    let mut blobs = Vec::with_capacity(blocks.len());
    for (block, _) in blocks {
        numbers.push(block.number);
        hashes.push(block.hash.to_ascii_lowercase());
        parents.push(block.parent_hash.to_ascii_lowercase());
        times.push(block.timestamp);
        miners.push(block.miner.to_ascii_lowercase());
        gas_used.push(block.gas_used);
        gas_limits.push(block.gas_limit);
        tx_counts.push(block.transactions.len() as i64);
        base_fees.push(block.base_fee_per_gas.as_deref());
        withdrawals.push(block.withdrawals.is_some() || block.withdrawals_root.is_some());
        slots.push(block.slot_number.map(i64::try_from).transpose()?);
        access_hashes.push(block.block_access_list_hash.map(|h| h.to_string()));
        blobs.push(block.blob_gas_used.is_some());
    }
    sqlx::query("INSERT INTO blocks(number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,
        transaction_count,base_fee_per_gas,withdrawals_enabled,blobs_enabled,slot_number,block_access_list_hash)
        SELECT number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,tx_count,fee::numeric,withdrawals,blobs,slot,access_hash
        FROM unnest($1::bigint[],$2::text[],$3::text[],$4::bigint[],$5::text[],$6::bigint[],
             $7::bigint[],$8::bigint[],$9::text[],$10::bool[],$11::bool[],$12::bigint[],$13::text[])
        AS headers(number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,tx_count,fee,withdrawals,blobs,slot,access_hash)")
        .bind(numbers).bind(hashes).bind(parents).bind(times).bind(miners)
        .bind(gas_used).bind(gas_limits).bind(tx_counts).bind(base_fees).bind(withdrawals).bind(blobs).bind(slots).bind(access_hashes)
        .execute(db).await?;
    Ok(())
}
