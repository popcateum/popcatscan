use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde_json::Value;

use crate::{
    api::{BLOCK_FIELDS, Config, Pagination, Result, normalize_hex, snapshot},
    model::{Block, Page},
};

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/address/{address}/blocks", get(blocks))
        .route("/api/address/{address}/analytics", get(analytics))
}

async fn blocks(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Query(query): Query<Pagination>,
) -> Result<Json<Page<Block>>> {
    let address = normalize_hex(&raw, 40)?;
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    // Count against the compact miner-only index, excluding the unproduced genesis header.
    let total = sqlx::query_scalar(
        "SELECT count(*) - (SELECT count(*) FROM blocks WHERE number=0 AND miner=$1)
         FROM blocks WHERE miner=$1",
    )
    .bind(&address)
    .fetch_one(&mut *db)
    .await?;
    let items = if let Some(slice) = window.slice(total) {
        let order = if slice.reversed { "ASC" } else { "DESC" };
        // Offset only the narrow producer/height index before retrieving full headers.
        sqlx::query_as(&format!(
            "WITH heights AS MATERIALIZED (
               SELECT number FROM blocks WHERE miner=$1 AND number>0
               ORDER BY number {order} LIMIT $2 OFFSET $3
             ) {BLOCK_FIELDS} JOIN heights USING(number) ORDER BY number DESC"
        ))
        .bind(&address)
        .bind(slice.limit)
        .bind(slice.offset)
        .fetch_all(&mut *db)
        .await?
    } else {
        Vec::new()
    };
    db.commit().await?;
    Ok(window.response(items, total))
}

async fn analytics(State(cfg): State<Config>, Path(raw): Path<String>) -> Result<Json<Value>> {
    let address = normalize_hex(&raw, 40)?;
    let result = sqlx::query_scalar(
        "WITH wallet AS MATERIALIZED (
           SELECT t.from_address=$1 AS sent,t.to_address=$1 AS received,t.value,t.status,
             t.gas_used*t.gas_price AS fee,
             (to_timestamp(b.timestamp) AT TIME ZONE 'UTC')::date AS day
           FROM transactions t JOIN blocks b ON b.number=t.block_number
           WHERE t.from_address=$1 OR t.to_address=$1
         ), daily AS (
           SELECT day AS date,count(*) FILTER (WHERE sent) AS sent,
             count(*) FILTER (WHERE received) AS received FROM wallet GROUP BY day
         )
         SELECT jsonb_build_object(
           'sentCount',count(*) FILTER (WHERE sent),
           'receivedCount',count(*) FILTER (WHERE received),
           'selfCount',count(*) FILTER (WHERE sent AND received),
           'failedCount',count(*) FILTER (WHERE status=false),
           'sentValue',coalesce(sum(value) FILTER (WHERE sent AND status),0)::text,
           'receivedValue',coalesce(sum(value) FILTER (WHERE received AND status),0)::text,
           'feesPaid',CASE WHEN count(*) FILTER (WHERE sent AND fee IS NULL)=0
                       THEN coalesce(sum(fee) FILTER (WHERE sent),0)::text END,
           'history',(SELECT coalesce(jsonb_agg(to_jsonb(daily) ORDER BY date),'[]'::jsonb) FROM daily)
         ) FROM wallet",
    )
    .bind(&address)
    .fetch_one(&cfg.db)
    .await?;
    Ok(Json(result))
}
