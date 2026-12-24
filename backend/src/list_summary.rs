use axum::{Json, extract::State};
use serde_json::Value;

use crate::api::{Config, Result};

pub async fn summary(State(cfg): State<Config>) -> Result<Json<Value>> {
    // Use the indexed tip as the clock, including on historical and demo networks.
    let summary = sqlx::query_scalar(
        "WITH tip AS (SELECT number,timestamp FROM blocks ORDER BY number DESC LIMIT 1),
         recent AS MATERIALIZED (
           SELECT b.number,b.transaction_count,b.gas_limit,b.gas_used,b.base_fee_per_gas
           FROM blocks b, tip
           WHERE b.timestamp BETWEEN tip.timestamp-86399 AND tip.timestamp
         ), block_stats AS (
           SELECT count(*) AS blocks,
             round(100.0 * sum(gas_used) / nullif(sum(gas_limit),0),2)::float8 AS utilization,
             sum(transaction_count) AS expected, count(base_fee_per_gas) AS london FROM recent
         ), fees AS (
           SELECT count(*) AS txs, count(t.gas_price*t.gas_used) AS priced,
             sum(t.gas_price*t.gas_used) AS total,
             count(t.gas_used) AS receipts, sum(t.gas_used*r.base_fee_per_gas) AS burnt
           FROM recent r JOIN transactions t ON t.block_number=r.number WHERE r.transaction_count>0
         )
         SELECT jsonb_build_object('height',(SELECT number FROM tip),'blocks',s.blocks,
           'utilization',s.utilization,'burntFeesWei',CASE WHEN s.london>0 AND f.receipts=s.expected THEN coalesce(f.burnt,0)::text END,'transactions',f.txs,
           'feesWei',CASE WHEN f.txs=f.priced THEN coalesce(f.total,0)::text END,
           'avgFeeWei',CASE WHEN f.txs=f.priced THEN round(f.total/nullif(f.txs,0))::text END)
         FROM block_stats s, fees f",
    )
    .fetch_one(&cfg.db)
    .await?;
    Ok(Json(summary))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[sqlx::test]
    #[ignore = "requires isolated PostgreSQL"]
    async fn amsterdam_charges_receipts_but_measures_header_utilization(
        db: sqlx::PgPool,
    ) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO blocks(number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,transaction_count,base_fee_per_gas)
            VALUES (9314416,'0x'||repeat('1',64),'0x'||repeat('0',64),1798109616,'0x'||repeat('a',40),183600,60000000,1,7)")
            .execute(&db).await?;
        sqlx::query("INSERT INTO transactions(hash,block_number,transaction_index,from_address,to_address,value,gas_price,gas,status,gas_used,input)
            VALUES ('0x'||repeat('2',64),9314416,0,'0x'||repeat('a',40),'0x'||repeat('b',40),2026000000000000000000,1000007,207391,true,204600,'0x')")
            .execute(&db).await?;
        let block: crate::model::Block = sqlx::query_as(crate::api::BLOCK_FIELDS)
            .fetch_one(&db)
            .await?;
        assert_eq!(block.charged_gas, Some(204600));
        let cfg = Config {
            db: db.clone(),
            inspector: None,
            chain_id: 1213,
            chain_name: "Popcateum".into(),
        };
        let Json(s) = summary(State(cfg.clone())).await.ok().unwrap();
        assert_eq!(s["burntFeesWei"], "1432200");
        assert_eq!(s["utilization"], 0.31);
        sqlx::query("UPDATE transactions SET gas_used=NULL")
            .execute(&db)
            .await?;
        let Json(s) = summary(State(cfg)).await.ok().unwrap();
        assert!(s["burntFeesWei"].is_null());
        Ok(())
    }
}
