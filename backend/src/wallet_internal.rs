use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};

use crate::{
    api::{Config, Pagination, Result, Window, normalize_hex, snapshot},
    blockchain_live::demo_page,
};

#[derive(FromRow)]
struct TraceCoverage {
    first: Option<i64>,
    last: Option<i64>,
    total_blocks: i64,
    completed: i64,
    pending: i64,
}

impl TraceCoverage {
    fn summary(&self, rpc_configured: bool) -> (&'static str, String) {
        let Some(last) = self.last else {
            return ("partial", "Waiting for the first indexed block.".into());
        };
        if self.pending > 0 && self.completed == 0 && !rpc_configured {
            return ("unconfigured", "A trace-enabled RPC connection is required to index internal calls for this chain.".into());
        }
        let mut note = if self.pending == 0 {
            "All indexed blocks with transactions have been checked for nested EVM calls.".into()
        } else {
            format!(
                "Execution traces cover {} of {} indexed blocks with transactions.",
                self.completed,
                self.completed + self.pending
            )
        };
        let from_genesis = self.total_blocks - 1 == last;
        if !from_genesis {
            note.push_str(" Some canonical block history is missing from the explorer.");
        }
        if self.pending > 0 && !rpc_configured {
            note.push_str(" Additional traces require an RPC connection.");
        }
        let status = if from_genesis && self.pending == 0 {
            "ready"
        } else {
            "partial"
        };
        (status, note)
    }
}

async fn page_items(
    db: &mut PgConnection,
    address: &str,
    window: &Window,
) -> Result<(i64, Vec<Value>)> {
    let total = sqlx::query_scalar(
        "SELECT count(*) FROM wallet_internal_calls
         WHERE data->>'from'=$1 OR data->>'to'=$1",
    )
    .bind(address)
    .fetch_one(&mut *db)
    .await?;
    let Some(slice) = window.slice(total) else {
        return Ok((total, Vec::new()));
    };
    // Each branch can walk its address index in page order. A self-call belongs to the first branch.
    let order = if slice.reversed {
        "block_number ASC, position DESC"
    } else {
        "block_number DESC, position ASC"
    };
    let sql = format!(
        "WITH keys AS MATERIALIZED (
           SELECT block_number, position FROM (
             (SELECT block_number, position FROM wallet_internal_calls WHERE data->>'from'=$1
              ORDER BY {order} LIMIT ($2::bigint+$3::bigint))
             UNION ALL
             (SELECT block_number, position FROM wallet_internal_calls
              WHERE data->>'to'=$1 AND data->>'from' IS DISTINCT FROM $1
              ORDER BY {order} LIMIT ($2::bigint+$3::bigint))
           ) matching ORDER BY {order} LIMIT $2 OFFSET $3
         )
         SELECT c.data FROM keys JOIN wallet_internal_calls c USING(block_number,position)
         ORDER BY c.block_number DESC, c.position ASC"
    );
    let items = sqlx::query_scalar(&sql)
        .bind(address)
        .bind(slice.limit)
        .bind(slice.offset)
        .fetch_all(db)
        .await?;
    Ok((total, items))
}

pub(crate) async fn list(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Query(query): Query<Pagination>,
) -> Result<Json<Value>> {
    let address = normalize_hex(&raw, 40)?;
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let demo: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='demo')",
    )
    .fetch_one(&mut *db)
    .await?;
    if demo {
        return demo_page(db, "internal", None, Some(&address), &window).await;
    }
    let coverage: TraceCoverage = sqlx::query_as(
        "SELECT (SELECT min(number) FROM blocks) AS first, (SELECT max(number) FROM blocks) AS last,
                t.total_blocks, q.completed, q.pending
         FROM chain_totals t CROSS JOIN (
           SELECT count(*) FILTER (WHERE complete) AS completed,
                  count(*) FILTER (WHERE NOT complete) AS pending FROM wallet_trace_blocks
         ) q",
    )
    .fetch_one(&mut *db)
    .await?;
    let (total, items) = page_items(&mut db, &address, &window).await?;
    db.commit().await?;
    let (status, note) = coverage.summary(cfg.inspector.is_some());
    Ok(Json(json!({
        "items":items, "total":total, "page":window.page, "pageSize":window.size,
        "fromBlock":coverage.first, "toBlock":coverage.last, "status":status, "note":note,
        "completedTraceBlocks":coverage.completed, "pendingTraceBlocks":coverage.pending,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_backfill_progress_and_empty_block_history() {
        let mut chain = TraceCoverage {
            first: Some(0),
            last: Some(99),
            total_blocks: 100,
            completed: 0,
            pending: 0,
        };
        assert_eq!(chain.summary(false).0, "ready"); // All 100 blocks are empty.
        chain.pending = 1;
        assert_eq!(chain.summary(false).0, "unconfigured");
        assert_eq!(chain.summary(true).0, "partial");
        chain.completed = 4;
        assert_eq!(chain.summary(false).0, "partial"); // Prior records remain available offline.
        chain.pending = 0;
        assert_eq!(chain.summary(false).0, "ready");
        chain.total_blocks = 90;
        assert_eq!(chain.summary(true).0, "partial"); // Local block history has gaps.
        chain.last = None;
        assert_eq!(chain.summary(true).0, "partial");
    }
}
