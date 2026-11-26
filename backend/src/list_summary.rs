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
             sum(gas_used*base_fee_per_gas)::text AS burnt FROM recent
         ), fees AS (
           SELECT count(*) AS txs, count(t.gas_price*t.gas_used) AS priced,
             sum(t.gas_price*t.gas_used) AS total
           FROM recent r JOIN transactions t ON t.block_number=r.number WHERE r.transaction_count>0
         )
         SELECT jsonb_build_object('height',(SELECT number FROM tip),'blocks',s.blocks,
           'utilization',s.utilization,'burntFeesWei',s.burnt,'transactions',f.txs,
           'feesWei',CASE WHEN f.txs=f.priced THEN coalesce(f.total,0)::text END,
           'avgFeeWei',CASE WHEN f.txs=f.priced THEN round(f.total/nullif(f.txs,0))::text END)
         FROM block_stats s, fees f",
    )
    .fetch_one(&cfg.db)
    .await?;
    Ok(Json(summary))
}
