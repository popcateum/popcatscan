use std::collections::BTreeMap;

use alloy_primitives::{Address, U256};
use anyhow::{Result, ensure};
use popcatscan::decode_label;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};

use crate::{
    events,
    rpc::{Node, Receipt},
    store,
};

fn address(value: Address) -> String {
    format!("{value:#x}")
}

pub async fn save(db: &mut PgConnection, height: i64, receipts: &[Receipt]) -> Result<()> {
    // The migration's trigger already marked empty blocks complete.
    if receipts.is_empty() {
        return Ok(());
    }

    crate::more_events::save(db, height, receipts).await?;
    let native: Vec<_> = receipts
        .iter()
        .filter(|r| r.status != Some(false))
        .flat_map(|r| &r.logs)
        .filter_map(|l| events::native(l).map(|event| (l, event)))
        .collect();
    for page in native.chunks(250) {
        let mut insert = QueryBuilder::<Postgres>::new(
            "INSERT INTO native_transfers
            (tx_hash, log_index, block_number, from_address, to_address, amount) ",
        );
        insert.push_values(page, |mut row, (log, (from, to, value))| {
            row.push_bind(log.transaction_hash.to_string())
                .push_bind(log.log_index)
                .push_bind(height)
                .push_bind(address(*from))
                .push_bind(address(*to))
                .push_bind(value.to_string())
                .push_unseparated("::text::numeric");
        });
        insert
            .push(" ON CONFLICT DO NOTHING")
            .build()
            .execute(&mut *db)
            .await?;
    }
    let mut contracts = BTreeMap::new();
    let mut transfers = Vec::new();
    let mut trades = Vec::new();
    for receipt in receipts {
        let hash = receipt.transaction_hash.to_ascii_lowercase();
        let (moves, sales) = events::decode(receipt);
        for event in moves {
            contracts.insert(event.contract, event.standard);
            transfers.push((hash.clone(), event));
        }
        trades.extend(sales.into_iter().map(|event| (hash.clone(), event)));
    }
    if !contracts.is_empty() {
        let mut insert = QueryBuilder::<Postgres>::new("INSERT INTO tokens(address,standard) ");
        insert.push_values(contracts, |mut row, (key, standard)| {
            row.push_bind(address(key)).push_bind(standard);
        });
        insert
            .push(" ON CONFLICT (address) DO NOTHING")
            .build()
            .execute(&mut *db)
            .await?;
    }
    for page in transfers.chunks(250) {
        let mut insert = QueryBuilder::<Postgres>::new("INSERT INTO token_transfers
            (tx_hash, log_index, batch_index, block_number, contract_address, from_address, to_address, token_id, amount) ");
        insert.push_values(page, |mut row, (hash, t)| {
            row.push_bind(hash)
                .push_bind(t.log_index)
                .push_bind(t.batch_index)
                .push_bind(height)
                .push_bind(address(t.contract))
                .push_bind(address(t.from))
                .push_bind(address(t.to))
                .push_bind(t.id.map(|v| v.to_string()))
                .push_unseparated("::text::numeric")
                .push_bind(t.amount.to_string())
                .push_unseparated("::text::numeric");
        });
        insert.build().execute(&mut *db).await?;
    }
    for (hash, t) in trades {
        sqlx::query("INSERT INTO nft_trades
                (tx_hash,log_index,block_number,marketplace,contract_address,token_id,amount,seller,buyer,payment_token,payment_amount)
                VALUES ($1,$2,$3,'Seaport',$4,$5::text::numeric,$6::text::numeric,$7,$8,$9,$10::text::numeric)")
            .bind(hash).bind(t.log_index).bind(height).bind(address(t.contract)).bind(t.id.to_string())
            .bind(t.amount.to_string()).bind(address(t.seller)).bind(address(t.buyer)).bind(t.payment_token.map(address))
            .bind(t.price.to_string()).execute(&mut *db).await?;
    }
    sqlx::query("INSERT INTO token_indexed_blocks VALUES ($1)")
        .bind(height)
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM token_backfill_queue WHERE block_number=$1")
        .bind(height)
        .execute(&mut *db)
        .await?;
    Ok(())
}

// Read complete historical receipts without holding a DB transaction or
// delaying ingestion of newly confirmed blocks. Skip an unavailable historical
// height for this pass so other available history can still make progress.
pub async fn backfill(pool: &PgPool, node: &Node) -> Result<()> {
    let rows: Vec<(i64,String)> = sqlx::query_as(
        "SELECT b.number,b.hash FROM token_backfill_queue q JOIN blocks b ON b.number=q.block_number
        WHERE q.retry_at <= now() ORDER BY q.retry_at, q.block_number LIMIT 16").fetch_all(pool).await?;
    for (height, expected_hash) in rows {
        if let Err(e) = backfill_block(pool, node, height, &expected_hash).await {
            tracing::warn!(height, "receipt backfill deferred: {e:#}");
            sqlx::query(
                "UPDATE token_backfill_queue q SET retry_at=now()+interval '60 seconds'
                FROM blocks b WHERE b.number=q.block_number AND b.hash=$2 AND q.block_number=$1",
            )
            .bind(height)
            .bind(expected_hash)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

async fn backfill_block(
    pool: &PgPool,
    node: &Node,
    height: i64,
    expected_hash: &str,
) -> Result<()> {
    let block = node.block(height).await?;
    ensure!(
        block.hash.eq_ignore_ascii_case(expected_hash),
        "RPC has a different canonical block"
    );
    let receipts = node.receipts(&block).await?;
    let mut db = store::writer(pool).await?;
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM token_backfill_queue q
        JOIN blocks b ON b.number=q.block_number WHERE q.block_number=$1 AND b.hash=$2)",
    )
    .bind(height)
    .bind(expected_hash)
    .fetch_one(&mut *db)
    .await?;
    if pending {
        ensure!(!receipts.is_empty(), "expected historical transactions");
        save(&mut db, height, &receipts).await?;
    }
    db.commit().await?;
    Ok(())
}

pub async fn refresh_metadata(pool: &PgPool, node: &Node) -> Result<()> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT t.address,t.standard FROM tokens t WHERE
        (t.metadata_checked_at IS NULL OR t.metadata_checked_at < now() - interval '1 day')
        AND EXISTS (SELECT 1 FROM token_transfers e WHERE e.contract_address=t.address)
        ORDER BY t.metadata_checked_at NULLS FIRST, t.address LIMIT 4",
    )
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let Some((height, hash)) = store::tip(&mut *pool.acquire().await?).await? else {
        return Ok(());
    };
    for (contract, standard) in rows {
        let (name, symbol) = tokio::join!(
            node.contract_call(&contract, "0x06fdde03", height),
            node.contract_call(&contract, "0x95d89b41", height)
        );
        let decimals: Option<i16> = if standard == "ERC-20" {
            node.contract_call(&contract, "0x313ce567", height)
                .await
                .ok()
                .filter(|b| b.len() == 32)
                .and_then(|b| u8::try_from(U256::from_be_slice(&b)).ok())
                .map(i16::from) // decimals() returns uint8
        } else {
            None
        };
        ensure!(
            node.hash(height).await? == hash,
            "chain changed during metadata queries"
        );
        sqlx::query(
            "UPDATE tokens SET name=coalesce($2,name),symbol=coalesce($3,symbol),
            decimals=coalesce($4,decimals),metadata_checked_at=now() WHERE address=$1 AND standard=$5
            AND EXISTS(SELECT 1 FROM blocks WHERE hash=$6)",
        )
        .bind(&contract)
        .bind(name.ok().and_then(|b| decode_label(&b)))
        .bind(symbol.ok().and_then(|b| decode_label(&b)))
        .bind(decimals)
        .bind(standard).bind(&hash)
        .execute(pool)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod amsterdam_tests {
    use super::*;
    use serde_json::json;

    const SYSTEM: &str = "0xfffffffffffffffffffffffffffffffffffffffe";

    async fn fixture(db: &PgPool) -> Result<()> {
        sqlx::query("INSERT INTO blocks(number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,transaction_count,base_fee_per_gas)
            VALUES (9314416,'0x'||repeat('1',64),'0x'||repeat('0',64),1798109616,'0x'||repeat('a',40),183600,60000000,1,7)")
            .execute(db).await?;
        sqlx::query("INSERT INTO transactions(hash,block_number,transaction_index,from_address,to_address,value,gas,status,gas_used,input)
            VALUES ('0x'||repeat('2',64),9314416,0,'0x'||repeat('a',40),'0x'||repeat('b',40),2026000000000000000000,207391,true,204600,'0x')")
            .execute(db).await?;
        Ok(())
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires isolated PostgreSQL"]
    async fn amsterdam_migrates_only_system_logs(pool: PgPool) -> Result<()> {
        for sql in [
            include_str!("../../../migrations/0001_explorer.sql"),
            include_str!("../../../migrations/0003_tokens.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&pool).await?;
        }
        fixture(&pool).await?;
        for (index, contract) in [SYSTEM, "0x1111111111111111111111111111111111111111"]
            .iter()
            .enumerate()
        {
            sqlx::query("INSERT INTO tokens(address,standard) VALUES ($1,'ERC-20')")
                .bind(contract)
                .execute(&pool)
                .await?;
            sqlx::query("INSERT INTO token_transfers(tx_hash,log_index,block_number,contract_address,from_address,to_address,amount)
                 SELECT hash,$1,block_number,$2,from_address,to_address,value FROM transactions")
                .bind(index as i64).bind(contract).execute(&pool).await?;
        }
        sqlx::raw_sql(include_str!(
            "../../../migrations/0032_native_transfers.sql"
        ))
        .execute(&pool)
        .await?;
        let counts: (i64, i64, i64, String) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM tokens),(SELECT count(*) FROM token_transfers),
            count(*),sum(amount)::text FROM native_transfers",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(counts, (1, 1, 1, "2026000000000000000000".into()));
        Ok(())
    }

    #[sqlx::test]
    #[ignore = "requires isolated PostgreSQL"]
    async fn amsterdam_live_and_reorg(pool: PgPool) -> Result<()> {
        fixture(&pool).await?;
        let hash = format!("0x{}", "2".repeat(64));
        let block = format!("0x{}", "1".repeat(64));
        let receipt = serde_json::from_value(
            json!({"transactionHash":hash,"transactionIndex":"0x0","blockHash":block,
            "status":"0x1","gasUsed":"0x31f38","logs":[{"transactionHash":hash,"transactionIndex":"0x0","blockHash":block,
                "blockNumber":"0x8e2070","logIndex":"0x0","address":SYSTEM,"data":format!("0x{:064x}",2026000000000000000000u128),
                "topics":["0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef",
                format!("0x{}{}","0".repeat(24),"a".repeat(40)),format!("0x{}{}","0".repeat(24),"b".repeat(40))]}]}),
        )?;
        let mut db = pool.acquire().await?;
        save(&mut db, 9314416, &[receipt]).await?;
        let count = || {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM native_transfers").fetch_one(&pool)
        };
        assert_eq!(count().await?, 1);
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM tokens")
                .fetch_one(&pool)
                .await?,
            0
        );
        sqlx::query("DELETE FROM blocks").execute(&pool).await?;
        assert_eq!(count().await?, 0);
        Ok(())
    }
}
