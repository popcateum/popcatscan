use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};

use crate::{
    api::{ApiError, Config, Result, snapshot},
    assets::{tip_timestamp, valid_days},
};

#[derive(Deserialize)]
pub struct StatsQuery {
    days: Option<i64>,
    end: Option<i64>,
}

#[derive(Serialize, FromRow)]
struct RankRow {
    address: String,
    count: i64,
    value: String,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Day {
    date: String,
    blocks: i64,
    transactions: i64,
    token_transfers: i64,
    nft_transfers: i64,
    gas_used: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    days: i64,
    start_timestamp: Option<i64>,
    end_timestamp: Option<i64>,
    total_blocks: i64,
    total_transactions: i64,
    active_senders: i64,
    active_recipients: i64,
    gas_used: String,
    senders: Vec<RankRow>,
    receivers: Vec<RankRow>,
    producers: Vec<RankRow>,
    contracts: Vec<RankRow>,
    history: Vec<Day>,
}

enum Participants {
    Senders,
    Receivers,
    Contracts,
}

async fn participant_rank(
    db: &mut PgConnection,
    category: Participants,
    start: Option<i64>,
    end: Option<i64>,
) -> Result<Vec<RankRow>> {
    let address = match category {
        Participants::Senders => "t.from_address",
        Participants::Receivers | Participants::Contracts => "t.to_address",
    };
    let filter = match category {
        Participants::Contracts => {
            "AND EXISTS(SELECT 1 FROM token_transfers e WHERE e.contract_address = t.to_address)"
        }
        _ => "",
    };
    // A failed transaction still counts as activity, but its native transfer did not settle.
    let query = format!(
        "SELECT {address} AS address, count(*) AS count,
        sum(CASE WHEN t.status IS FALSE THEN 0 ELSE t.value END)::text AS value
        FROM blocks b JOIN transactions t ON t.block_number = b.number
        WHERE b.timestamp BETWEEN $1 AND $2 AND {address} IS NOT NULL {filter}
        GROUP BY {address} ORDER BY count(*) DESC, {address} LIMIT 10"
    );
    Ok(sqlx::query_as(&query)
        .bind(start)
        .bind(end)
        .fetch_all(db)
        .await?)
}

pub async fn stats(State(cfg): State<Config>, Query(q): Query<StatsQuery>) -> Result<Json<Stats>> {
    let days = valid_days(q.days.unwrap_or(7))?;
    if q.end.is_some_and(|n| n < 0) {
        return Err(ApiError::BadRequest(
            "End must be a nonnegative Unix timestamp",
        ));
    }
    let mut db = snapshot(&cfg.db).await?;
    let end = tip_timestamp(&mut db)
        .await?
        .map(|tip| q.end.unwrap_or(tip).min(tip));
    let start = end.map(|ts| (ts - days * 86400 + 1).max(0));
    let (total_blocks,total_transactions,gas_used) = sqlx::query_as(
        "SELECT count(*), coalesce(sum(transaction_count),0)::bigint, coalesce(sum(gas_used),0)::text
        FROM blocks WHERE timestamp BETWEEN $1 AND $2",
    ).bind(start).bind(end).fetch_one(&mut *db).await?;
    let (active_senders,active_recipients) = sqlx::query_as(
        "SELECT count(DISTINCT t.from_address), count(DISTINCT t.to_address)
        FROM transactions t JOIN blocks b ON b.number = t.block_number WHERE b.timestamp BETWEEN $1 AND $2",
    ).bind(start).bind(end).fetch_one(&mut *db).await?;
    let senders = participant_rank(&mut db, Participants::Senders, start, end).await?;
    let receivers = participant_rank(&mut db, Participants::Receivers, start, end).await?;
    let contracts = participant_rank(&mut db, Participants::Contracts, start, end).await?;
    let producers = sqlx::query_as(
        "SELECT miner AS address, count(*) AS count, sum(gas_used)::text AS value
        FROM blocks WHERE timestamp BETWEEN $1 AND $2 GROUP BY miner ORDER BY count(*) DESC, miner LIMIT 10",
    ).bind(start).bind(end).fetch_all(&mut *db).await?;
    // Group blocks and transfer events separately so logs cannot multiply block gas or transaction totals.
    let history = sqlx::query_as(
        "WITH days AS (
            SELECT generate_series($1::bigint / 86400, $2::bigint / 86400) AS day
        ), blocks_by_day AS (
            SELECT timestamp / 86400 AS day, count(*) AS blocks,
                sum(transaction_count)::bigint AS transactions, sum(gas_used) AS gas
            FROM blocks WHERE timestamp BETWEEN $1 AND $2 GROUP BY timestamp / 86400
        ), assets_by_day AS (
            SELECT b.timestamp / 86400 AS day, count(*) AS transfers,
                count(*) FILTER (WHERE t.standard <> 'ERC-20') AS nfts
            FROM blocks b JOIN token_transfers e ON b.number = e.block_number
            JOIN tokens t ON t.address = e.contract_address
            WHERE b.timestamp BETWEEN $1 AND $2 GROUP BY b.timestamp / 86400
        )
        SELECT to_char(date '1970-01-01' + d.day::integer, 'YYYY-MM-DD') AS date,
            coalesce(b.blocks,0) AS blocks, coalesce(b.transactions,0) AS transactions,
            coalesce(a.transfers,0) AS token_transfers, coalesce(a.nfts,0) AS nft_transfers,
            coalesce(b.gas,0)::text AS gas_used FROM days d
        LEFT JOIN blocks_by_day b USING(day) LEFT JOIN assets_by_day a USING(day) ORDER BY d.day",
    )
    .bind(start)
    .bind(end)
    .fetch_all(&mut *db)
    .await?;
    db.commit().await?;
    Ok(Json(Stats {
        days,
        start_timestamp: start,
        end_timestamp: end,
        total_blocks,
        total_transactions,
        active_senders,
        active_recipients,
        gas_used,
        senders,
        receivers,
        contracts,
        producers,
        history,
    }))
}
