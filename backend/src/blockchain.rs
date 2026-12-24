use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection, Postgres, QueryBuilder};

use crate::api::{ApiError, Config, Pagination, Result, Window, snapshot};

pub fn router() -> Router<Config> {
    Router::new().route("/api/blockchain/{kind}", get(list))
}

#[derive(Serialize)]
pub(crate) struct Details<T> {
    #[serde(flatten)]
    pub record: T,
    #[serde(rename = "systemLabel")]
    pub system_label: Option<String>,
    pub protocols: Vec<String>,
}

pub(crate) async fn protocols(
    db: &mut sqlx::PgConnection,
    number: i64,
    tx: Option<&str>,
) -> Result<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT DISTINCT kind FROM blockchain_entries WHERE block_number=$1
        AND ($2::text IS NULL OR data->>'txHash'=$2) ORDER BY kind",
    )
    .bind(number)
    .bind(tx)
    .fetch_all(db)
    .await?)
}

#[derive(FromRow)]
struct Coverage {
    first: Option<i64>,
    last: Option<i64>,
    pending: i64,
    withdrawals: Option<bool>,
    blobs: Option<bool>,
    has_bridge: bool,
    has_deposit_contract: bool,
}

impl Coverage {
    fn describe(&self, kind: &str, total: i64) -> (&'static str, String) {
        if kind == "forks" {
            return ("ready", "Displaced blocks seen by this explorer while sampling recent heads or reconciling confirmed history. Forks between observations may be missed.".into());
        }
        match kind {
            "cross-chain" if !self.has_bridge => return ("unconfigured",
                "No OP Standard Bridge is registered for this network. The registry identifies the local bridge and the remote chain.".into()),
            "deposits" if !self.has_deposit_contract => return ("unconfigured",
                "No beacon deposit contract is registered for this network.".into()),
            _ => {}
        }
        let evidence = match kind {
            "cross-chain" => {
                "Initiations and finalizations emitted by registered OP Standard Bridges. Each row records the local side of a transfer."
            }
            "deposits" => {
                "Deposit events from the configured beacon deposit contracts. The amount is recorded by the execution chain."
            }
            "builder-requests" => {
                "Builder deposits and exits queued on the execution layer. Consensus processing can occur later. Search by public key to follow a request."
            }
            "withdrawals" => {
                "Validator and builder withdrawals included in execution blocks, with amounts supplied in gwei."
            }
            "blobs" => {
                "Versioned hashes referenced by blob transactions. The execution index stores blob references."
            }
            "aa" => "User operations recorded by recognized ERC-4337 EntryPoint contracts.",
            "authorizations" => {
                "Signed EIP-7702 authorization tuples included in transactions. A recovered signer identifies the authority. Applying a delegation also depends on account state."
            }
            "uncles" => "Uncle headers referenced by indexed canonical blocks.",
            _ => unreachable!(),
        };
        if self.first.is_none() {
            return (
                "partial",
                format!("{evidence} Waiting for the first indexed block."),
            );
        }
        if self.pending > 0 {
            return (
                "partial",
                format!(
                    "{evidence} {} indexed blocks are awaiting protocol data processing.",
                    self.pending
                ),
            );
        }
        if total == 0 {
            match kind {
                "withdrawals" if self.withdrawals == Some(false) => return ("unsupported",
                    "The latest inspected execution block has no withdrawals field. No validator withdrawals were found in the indexed range.".into()),
                "blobs" if self.blobs == Some(false) => return ("unsupported",
                    "The latest inspected execution block has no blob gas fields. No blob references were found in the indexed range.".into()),
                _ => {}
            }
        }
        ("ready", evidence.into())
    }
}

#[derive(Deserialize)]
struct Options {
    q: Option<String>,
}

fn parse_search(q: Option<String>) -> Result<(Option<i64>, Option<String>)> {
    let term = q.as_deref().unwrap_or("").trim();
    if term.is_empty() {
        return Ok((None, None));
    }
    if term.bytes().all(|b| b.is_ascii_digit()) {
        return term
            .parse::<i64>()
            .ok()
            .map(|n| (Some(n), None))
            .ok_or(ApiError::BadRequest("Invalid block height"));
    }
    let term = term.to_ascii_lowercase();
    if term.starts_with("0x")
        && matches!(term.len(), 42 | 66 | 98 | 194)
        && term.as_bytes()[2..].iter().all(u8::is_ascii_hexdigit)
    {
        return Ok((None, Some(term)));
    }
    Err(ApiError::BadRequest(
        "Enter a block number, full address, public key or hash",
    ))
}

fn matching_entries<'a>(
    select: &'static str,
    kind: &'a str,
    height: Option<i64>,
    identifier: Option<&'a str>,
) -> QueryBuilder<'a, Postgres> {
    let mut query = QueryBuilder::new(select);
    query
        .push(" FROM blockchain_entries e WHERE e.kind=")
        .push_bind(kind);
    if let Some(height) = height {
        query.push(" AND e.block_number=").push_bind(height);
    }
    if let Some(id) = identifier {
        query.push(" AND e.data @> ANY(ARRAY(SELECT jsonb_build_object(field,")
            .push_bind(id).push("::text) FROM unnest(ARRAY['txHash','from','to','publicKey',
            'withdrawalCredentials','sourceAddress','depositContract','hash','sender','userOpHash','paymaster','entryPoint',
            'bundler','authority','delegate','miner','bridge','localToken','remoteToken']) field))");
    }
    query
}

async fn entry_page(
    db: &mut PgConnection,
    kind: &str,
    height: Option<i64>,
    identifier: Option<&str>,
    window: &Window,
) -> Result<(i64, Vec<Value>)> {
    let total = matching_entries("SELECT count(*)", kind, height, identifier)
        .build_query_scalar()
        .fetch_one(&mut *db)
        .await?;
    let Some(slice) = window.slice(total) else {
        return Ok((total, Vec::new()));
    };
    // Page through the event index first. Only the selected events need block timestamps and JSON.
    let mut query = matching_entries(
        "WITH slice AS MATERIALIZED (SELECT e.block_number,e.position",
        kind,
        height,
        identifier,
    );
    query.push(if slice.reversed {
        " ORDER BY e.block_number ASC,e.position ASC"
    } else {
        " ORDER BY e.block_number DESC,e.position DESC"
    });
    query.push(" LIMIT ").push_bind(slice.limit).push(" OFFSET ").push_bind(slice.offset)
        .push(") SELECT e.data || jsonb_build_object('blockNumber',s.block_number,'timestamp',b.timestamp)
            FROM slice s JOIN blockchain_entries e
            ON e.kind=$1 AND (e.block_number,e.position)=(s.block_number,s.position)
            JOIN blocks b ON b.number=s.block_number ORDER BY s.block_number DESC,s.position DESC");
    let items = query.build_query_scalar().fetch_all(db).await?;
    Ok((total, items))
}

async fn list(
    State(config): State<Config>,
    Path(kind): Path<String>,
    Query(pagination): Query<Pagination>,
    Query(query): Query<Options>,
) -> Result<Json<Value>> {
    if !matches!(
        kind.as_str(),
        "cross-chain"
            | "deposits"
            | "builder-requests"
            | "withdrawals"
            | "blobs"
            | "aa"
            | "authorizations"
            | "forks"
            | "uncles"
    ) {
        return Err(ApiError::Missing);
    }
    let window = pagination.window()?;
    let (height, identifier) = parse_search(query.q)?;
    let mut db = snapshot(&config.db).await?;
    let mut coverage: Coverage = sqlx::query_as(
        "SELECT (SELECT min(number) FROM blocks) AS first, (SELECT max(number) FROM blocks) AS last,
        (SELECT count(*) FROM blockchain_backfill_queue) AS pending,
        (SELECT withdrawals_enabled FROM blocks ORDER BY number DESC LIMIT 1) AS withdrawals,
        (SELECT blobs_enabled FROM blocks ORDER BY number DESC LIMIT 1) AS blobs,
        EXISTS(SELECT FROM blockchain_bridges WHERE chain_id=$1) AS has_bridge,
        EXISTS(SELECT FROM blockchain_deposit_contracts WHERE chain_id=$1) AS has_deposit_contract",
    ).bind(config.chain_id).fetch_one(&mut *db).await?;
    let (total, items) = if kind == "forks" {
        let head: Option<i64> = sqlx::query_scalar("SELECT max(number) FROM observed_heads")
            .fetch_one(&mut *db)
            .await?;
        coverage.last = coverage.last.max(head);
        let matching = "FROM forked_blocks f LEFT JOIN blocks b ON b.number=f.number
            LEFT JOIN observed_heads h ON h.number=f.number
            WHERE f.hash IS DISTINCT FROM coalesce(h.hash,b.hash)
            AND ($1::bigint IS NULL OR f.number=$1)
            AND ($2::text IS NULL OR $2 IN (f.hash,f.parent_hash,f.miner,coalesce(h.hash,b.hash)))";
        let total = sqlx::query_scalar::<_, i64>(&format!("SELECT count(*) {matching}"))
            .bind(height)
            .bind(&identifier)
            .fetch_one(&mut *db)
            .await?;
        let mut items = Vec::new();
        if let Some(slice) = window.slice(total) {
            let order = if slice.reversed {
                "f.number ASC,f.hash DESC"
            } else {
                "f.number DESC,f.hash ASC"
            };
            items = sqlx::query_scalar::<_, Value>(&format!(
                "SELECT jsonb_build_object('blockNumber',f.number,'hash',f.hash,'parentHash',f.parent_hash,
                'timestamp',f.timestamp,'miner',f.miner,'transactionCount',f.transaction_count,
                'observedAt',floor(extract(epoch FROM f.observed_at))::bigint,'canonicalHash',coalesce(h.hash,b.hash),
                'indexed',b.hash IS NOT NULL AND b.hash IS NOT DISTINCT FROM coalesce(h.hash,b.hash))
                {matching} ORDER BY {order} LIMIT $3 OFFSET $4"
            )).bind(height).bind(&identifier).bind(slice.limit).bind(slice.offset).fetch_all(&mut *db).await?;
            if slice.reversed {
                items.reverse();
            }
        }
        (total, items)
    } else {
        entry_page(&mut db, &kind, height, identifier.as_deref(), &window).await?
    };
    db.commit().await?;
    let (status, note) = coverage.describe(&kind, total);
    Ok(Json(
        json!({"items":items,"total":total,"page":window.page,"pageSize":window.size,
        "status":status,"note":note,"fromBlock":coverage.first,"toBlock":coverage.last}),
    ))
}
