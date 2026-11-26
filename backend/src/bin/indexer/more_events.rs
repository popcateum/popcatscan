use crate::{
    rpc::{Node, Receipt},
    store,
};
use alloy_primitives::{B256, keccak256};
use anyhow::{Result, ensure};
use futures_util::{StreamExt, stream};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use std::sync::LazyLock;

static TOPICS: LazyLock<[B256; 6]> = LazyLock::new(|| {
    [
        "Approval(address,address,uint256)",
        "ApprovalForAll(address,address,bool)",
        "Swap(address,uint256,uint256,uint256,uint256,address)",
        "Swap(address,address,int256,int256,uint160,uint128,int24)",
        "PairCreated(address,address,address,uint256)",
        "PoolCreated(address,address,uint24,int24,address)",
    ]
    .map(keccak256)
});

pub async fn save(db: &mut PgConnection, height: i64, receipts: &[Receipt]) -> Result<()> {
    for receipt in receipts {
        if receipt.status == Some(true)
            && let Some(address) = receipt
                .contract_address
                .filter(|address| !address.is_zero())
        {
            sqlx::query(
                "INSERT INTO more_contract_creations(address,tx_hash,block_number,deployer)
                 SELECT $1,hash,block_number,from_address FROM transactions
                 WHERE hash=$2 AND block_number=$3 AND to_address IS NULL
                 ON CONFLICT DO NOTHING",
            )
            .bind(format!("{address:#x}"))
            .bind(receipt.transaction_hash.to_lowercase())
            .bind(height)
            .execute(&mut *db)
            .await?;
        }
    }
    let logs: Vec<_> = receipts
        .iter()
        .filter(|r| r.status != Some(false))
        .flat_map(|r| &r.logs)
        .filter(|l| l.topics.first().is_some_and(|t| TOPICS.contains(t)))
        .collect();
    for chunk in logs.chunks(128) {
        let mut q = QueryBuilder::<Postgres>::new(
            "INSERT INTO more_event_logs(block_number,tx_hash,log_index,address,topics,data) ",
        );
        q.push_values(chunk, |mut r, l| {
            r.push_bind(height)
                .push_bind(l.transaction_hash.to_string())
                .push_bind(l.log_index)
                .push_bind(format!("{:#x}", l.address))
                .push_bind(l.topics.iter().map(ToString::to_string).collect::<Vec<_>>())
                .push_bind(l.data.to_string());
        })
        .push(" ON CONFLICT DO NOTHING")
        .build()
        .execute(&mut *db)
        .await?;
    }
    sqlx::query("DELETE FROM more_event_queue WHERE block_number=$1")
        .bind(height)
        .execute(db)
        .await?;
    Ok(())
}

async fn restore(pool: &PgPool, node: &Node, height: i64, hash: &str) -> Result<()> {
    let block = node.block(height).await?;
    ensure!(
        block.hash.eq_ignore_ascii_case(hash),
        "canonical block changed"
    );
    let receipts = node.receipts(&block).await?;
    let mut db = store::writer(pool).await?;
    let pending:bool=sqlx::query_scalar("SELECT EXISTS(SELECT FROM more_event_queue q JOIN blocks b ON b.number=q.block_number WHERE b.number=$1 AND b.hash=$2)")
        .bind(height).bind(hash).fetch_one(&mut *db).await?;
    if pending {
        save(&mut db, height, &receipts).await?;
    }
    db.commit().await?;
    Ok(())
}

pub async fn backfill(pool: &PgPool, node: &Node) -> Result<bool> {
    let batch:Vec<(i64,String)>=sqlx::query_as("SELECT block_number,hash FROM more_event_queue q JOIN blocks b ON b.number=q.block_number WHERE retry_at<=now() ORDER BY retry_at,block_number DESC LIMIT 32")
        .fetch_all(pool).await?;
    let found = !batch.is_empty();
    let mut jobs=stream::iter(batch).map(|(height,hash)|async move {
        if let Err(error)=restore(pool,node,height,&hash).await {
            tracing::warn!(height,"event log backfill deferred: {error:#}");
            sqlx::query("UPDATE more_event_queue q SET retry_at=now()+interval '60 seconds' FROM blocks b WHERE b.number=$1 AND b.hash=$2 AND q.block_number=b.number")
                .bind(height).bind(hash).execute(pool).await?;
        }
        Ok::<_,sqlx::Error>(())
    }).buffer_unordered(4);
    while let Some(result) = jobs.next().await {
        result?;
    }
    Ok(found)
}
