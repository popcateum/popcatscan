use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, Postgres, QueryBuilder, postgres::PgRow};

use crate::{
    api::{ApiError, Config, PageSlice, Pagination, Result, Window, normalize_hex, snapshot},
    model::Page,
};

const ZERO: &str = "0x0000000000000000000000000000000000000000";
const MAX_UINT256: &str =
    "115792089237316195423570985008687907853269984665640564039457584007913129639935";

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/tokens", get(tokens))
        .route("/api/nfts", get(nfts))
        .route("/api/nfts/top-mints", get(top_mints))
        .route("/api/token/{address}", get(token))
        .route("/api/token/{address}/flow", get(flow))
        .route("/api/token/{address}/holders", get(holders))
        .route("/api/token-transfers", get(transfers))
        .route("/api/nfts/transfers", get(nft_transfers))
        .route("/api/nfts/mints", get(mints))
        .route("/api/nfts/trades", get(trades))
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Asset {
    address: String,
    has_logo: bool,
    standard: String,
    name: Option<String>,
    symbol: Option<String>,
    decimals: Option<i16>,
    transfer_count: i64,
    mint_count: i64,
    holder_count: i64,
    item_count: i64,
    sale_count: i64,
    last_transfer_block: Option<i64>,
    rank: Option<i64>,
    indexed: bool,
    total_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    holders_overview: Option<serde_json::Value>,
    #[sqlx(skip)]
    #[serde(skip_serializing_if = "Option::is_none")]
    verified_contract: Option<bool>,
    #[serde(skip)]
    count_for_page: i64,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Transfer {
    hash: String,
    has_logo: bool,
    block_number: i64,
    timestamp: i64,
    log_index: i64,
    batch_index: i64,
    contract_address: String,
    standard: String,
    name: Option<String>,
    symbol: Option<String>,
    decimals: Option<i16>,
    from: String,
    to: String,
    token_id: Option<String>,
    amount: String,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Trade {
    hash: String,
    has_logo: bool,
    block_number: i64,
    timestamp: i64,
    log_index: i64,
    marketplace: String,
    contract_address: String,
    name: Option<String>,
    symbol: Option<String>,
    standard: String,
    token_id: String,
    amount: String,
    seller: String,
    buyer: String,
    payment_token: Option<String>,
    payment_amount: String,
    payment_symbol: Option<String>,
    payment_decimals: Option<i16>,
}

#[derive(Default, Deserialize)]
struct AssetFilter {
    q: Option<String>,
    standard: Option<String>,
    days: Option<i64>,
}

fn standard(raw: Option<&str>, nft_only: bool) -> Result<Option<&str>> {
    match raw {
        Some("ERC-20") if nft_only => Err(ApiError::BadRequest("Select ERC-721 or ERC-1155")),
        Some("ERC-20" | "ERC-721" | "ERC-1155") | None => Ok(raw),
        _ => Err(ApiError::BadRequest("Unknown token standard")),
    }
}

pub(crate) fn valid_days(days: i64) -> Result<i64> {
    if (1..=90).contains(&days) {
        Ok(days)
    } else {
        Err(ApiError::BadRequest("Use a window of 1 to 90 days"))
    }
}

pub(crate) async fn tip_timestamp(db: &mut PgConnection) -> Result<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT timestamp FROM blocks ORDER BY number DESC LIMIT 1")
            .fetch_optional(db)
            .await?,
    )
}

// All rolling windows use the newest indexed block as their reference time, including historical chains.
async fn since(db: &mut PgConnection, days: Option<i64>) -> Result<Option<i64>> {
    match days {
        Some(n) => {
            let seconds = valid_days(n)? * 86400;
            Ok(tip_timestamp(db)
                .await?
                .map(|tip| (tip - seconds + 1).max(0)))
        }
        None => Ok(None),
    }
}

enum Ranking {
    Tokens,
    Nfts,
    Mints,
    Detail(String),
}

// Aggregate by token ID first so that ERC-1155 balances from different items never cancel.
pub(crate) fn positive_balances(contract: &str) -> String {
    format!("SELECT owner, e.token_id, sum(delta) AS quantity FROM token_transfers e
        CROSS JOIN LATERAL (VALUES (e.to_address,e.amount),(e.from_address,-e.amount)) movement(owner,delta)
        WHERE e.contract_address={contract} AND owner<>'{ZERO}'
        GROUP BY owner,e.token_id HAVING sum(delta)>0")
}

#[derive(FromRow, Serialize)]
struct Holder {
    address: String,
    quantity: String,
    #[serde(skip)]
    total: i64,
}

async fn holders(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Query(p): Query<Pagination>,
) -> Result<Json<Page<Holder>>> {
    let address = normalize_hex(&raw, 40)?;
    let window = p.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let balances = positive_balances("$1");
    let sql = format!(
        "WITH positive AS ({balances}), owners AS (
      SELECT owner,sum(quantity) AS quantity FROM positive GROUP BY owner)
      SELECT owner AS address, quantity::text AS quantity, count(*) OVER() AS total
      FROM owners ORDER BY owners.quantity DESC,owner LIMIT $2 OFFSET $3"
    );
    let rows: Vec<Holder> = sqlx::query_as(&sql)
        .bind(&address)
        .bind(window.size)
        .bind(window.offset)
        .fetch_all(&mut *db)
        .await?;
    let total = if let Some(h) = rows.first() {
        h.total
    } else if window.page > 1 {
        sqlx::query_scalar(&format!(
            "SELECT count(DISTINCT owner) FROM ({balances}) balances"
        ))
        .bind(&address)
        .fetch_one(&mut *db)
        .await?
    } else {
        0
    };
    db.commit().await?;
    Ok(window.response(rows, total))
}

async fn ranked_assets(
    db: &mut PgConnection,
    kind: Ranking,
    filter: AssetFilter,
    window: &Window,
) -> Result<(Vec<Asset>, i64)> {
    let nft_only = matches!(kind, Ranking::Nfts | Ranking::Mints);
    let requested_standard = standard(filter.standard.as_deref(), nft_only)?;
    let selected_standard = if matches!(kind, Ranking::Tokens) {
        if requested_standard.is_some_and(|s| s != "ERC-20") {
            return Err(ApiError::BadRequest("Select ERC-20 for the token ranking"));
        }
        Some("ERC-20")
    } else {
        requested_standard
    };
    let by_mints = matches!(kind, Ranking::Mints);
    let address = match kind {
        Ranking::Detail(ref address) => Some(address.as_str()),
        _ => None,
    };
    let q = filter.q.as_deref().unwrap_or("").trim();
    let start = since(db, filter.days).await?;
    let cte = "
        WITH activity AS (
            SELECT e.contract_address, count(*) AS transfer_count,
                count(*) FILTER (WHERE e.from_address = '0x0000000000000000000000000000000000000000') AS mint_count,
                max(e.block_number) AS last_transfer_block
            FROM token_transfers e JOIN blocks b ON b.number = e.block_number
            WHERE ($1::bigint IS NULL OR b.timestamp >= $1)
            GROUP BY e.contract_address
        ), ranked AS (
            SELECT t.address, t.standard, t.name, t.symbol, t.decimals, a.transfer_count, a.mint_count,
                   a.last_transfer_block, row_number() OVER (
                      PARTITION BY (t.standard = 'ERC-20')
                      ORDER BY CASE WHEN $2 THEN a.mint_count ELSE a.transfer_count END DESC,
                               a.transfer_count DESC, t.address
                   ) AS rank
            FROM activity a JOIN tokens t ON t.address = a.contract_address
            WHERE (NOT $2 OR a.mint_count > 0) AND ($3::text IS NULL OR $3 = t.standard)
              AND (NOT $4 OR t.standard <> 'ERC-20')
        ), filtered AS (
            SELECT * FROM ranked WHERE ($5::text IS NULL OR address = $5)
              AND (strpos(address, lower($6)) > 0 OR strpos(lower(name), lower($6)) > 0
                   OR strpos(lower(symbol), lower($6)) > 0)
        )";
    // Compute balances only for this page. ERC-1155 balances are independent for each token ID.
    let balances = positive_balances("page.address");
    let holder_summary = if matches!(kind, Ranking::Detail(_)) {
        format!(include_str!("holders_overview.sql"), balances = balances)
    } else {
        format!(
            "SELECT count(DISTINCT owner) AS holder_count, count(DISTINCT token_id) AS item_count,
            NULL::jsonb AS holders_overview FROM ({balances}) balances"
        )
    };
    let rows = format!("{cte}, page AS (
            SELECT *, count(*) OVER () AS count_for_page FROM filtered ORDER BY rank LIMIT $7 OFFSET $8
        )
        SELECT page.*, h.*, TRUE AS indexed, NULL::text AS total_supply,
               EXISTS(SELECT FROM approved_token_profiles p WHERE p.address=page.address AND p.has_logo) AS has_logo,
               CASE WHEN page.standard='ERC-20' THEN 0 ELSE
                 (SELECT count(*) FROM nft_trades n JOIN blocks b ON b.number=n.block_number
                  WHERE n.contract_address=page.address AND ($1::bigint IS NULL OR b.timestamp >= $1))
               END AS sale_count
        FROM page CROSS JOIN LATERAL ({holder_summary}) h ORDER BY page.rank");
    let assets: Vec<Asset> = sqlx::query_as(&rows)
        .bind(start)
        .bind(by_mints)
        .bind(selected_standard)
        .bind(nft_only)
        .bind(address)
        .bind(q)
        .bind(window.size)
        .bind(window.offset)
        .fetch_all(&mut *db)
        .await?;
    // An offset past the last row still needs the true total to build pagination.
    let total = match assets.first() {
        Some(asset) => asset.count_for_page,
        None if window.offset > 0 => {
            let counts = format!("{cte} SELECT count(*) FROM filtered");
            sqlx::query_scalar(&counts)
                .bind(start)
                .bind(by_mints)
                .bind(selected_standard)
                .bind(nft_only)
                .bind(address)
                .bind(q)
                .fetch_one(db)
                .await?
        }
        None => 0,
    };
    Ok((assets, total))
}

async fn ranking(
    cfg: Config,
    pagination: Pagination,
    filter: AssetFilter,
    kind: Ranking,
) -> Result<Json<Page<Asset>>> {
    let window = pagination.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let (rows, total) = ranked_assets(&mut db, kind, filter, &window).await?;
    db.commit().await?;
    Ok(window.response(rows, total))
}

async fn tokens(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<AssetFilter>,
) -> Result<Json<Page<Asset>>> {
    ranking(cfg, page, filter, Ranking::Tokens).await
}

async fn nfts(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<AssetFilter>,
) -> Result<Json<Page<Asset>>> {
    ranking(cfg, page, filter, Ranking::Nfts).await
}

async fn top_mints(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<AssetFilter>,
) -> Result<Json<Page<Asset>>> {
    ranking(cfg, page, filter, Ranking::Mints).await
}

async fn has_transfers(db: &mut PgConnection, address: &str) -> Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM token_transfers WHERE contract_address = $1)",
    )
    .bind(address)
    .fetch_one(db)
    .await?)
}

async fn live_metadata(cfg: &Config, address: &str) -> Result<crate::inspector::Metadata> {
    let chain_id: Option<String> = sqlx::query_scalar(
        "SELECT value FROM explorer_meta WHERE key = 'chain_id'
        AND EXISTS (SELECT 1 FROM explorer_meta WHERE key = 'data_mode' AND value = 'live')",
    )
    .fetch_optional(&cfg.db)
    .await?;
    let chain_id = chain_id
        .ok_or(ApiError::Missing)?
        .parse()
        .map_err(|_| ApiError::InvalidChainId)?;
    cfg.inspector
        .as_ref()
        .ok_or(ApiError::RpcUnavailable)?
        .inspect(chain_id, address)
        .await
}

async fn token(State(cfg): State<Config>, Path(address): Path<String>) -> Result<Json<Asset>> {
    let address = normalize_hex(&address, 40)?;
    let mut db = snapshot(&cfg.db).await?;
    let verified = crate::blockchain_live::is_verified_contract(&mut db, &address).await?;
    if has_transfers(&mut db, &address).await? {
        let window = Pagination::default().window()?;
        let (assets, _) = ranked_assets(
            &mut db,
            Ranking::Detail(address.clone()),
            AssetFilter::default(),
            &window,
        )
        .await?;
        db.commit().await?;
        let mut asset = assets.into_iter().next().ok_or(ApiError::Missing)?;
        asset.verified_contract = Some(verified);
        if let Ok(metadata) = live_metadata(&cfg, &address).await {
            asset.total_supply = metadata.supply;
        }
        return Ok(Json(asset));
    }
    let has_logo = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM approved_token_profiles WHERE address=$1 AND has_logo)",
    )
    .bind(&address)
    .fetch_one(&mut *db)
    .await?;
    db.commit().await?;
    let metadata = live_metadata(&cfg, &address).await?;
    Ok(Json(Asset {
        address,
        has_logo,
        standard: metadata.standard.to_owned(),
        name: metadata.name,
        symbol: metadata.symbol,
        decimals: metadata.decimals,
        total_supply: metadata.supply,
        holders_overview: None,
        verified_contract: Some(verified),
        indexed: false,
        last_transfer_block: None,
        rank: None,
        transfer_count: 0,
        mint_count: 0,
        holder_count: 0,
        item_count: 0,
        sale_count: 0,
        count_for_page: 0,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EventFilter {
    contract: Option<String>,
    token_id: Option<String>,
    tx: Option<String>,
    address: Option<String>,
    standard: Option<String>,
    days: Option<i64>,
}

fn uint256(raw: &str) -> Result<String> {
    if raw.is_empty() || !raw.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::BadRequest(
            "Token ID must be an unsigned decimal integer",
        ));
    }
    let compact = raw.trim_start_matches('0');
    if compact.len() > MAX_UINT256.len()
        || compact.len() == MAX_UINT256.len() && compact > MAX_UINT256
    {
        return Err(ApiError::BadRequest("Token ID exceeds uint256"));
    }
    Ok(if compact.is_empty() {
        "0".into()
    } else {
        compact.to_owned()
    })
}

#[derive(Clone, Copy)]
enum Events {
    Transfers,
    NftTransfers,
    Mints,
    Trades,
}

struct EventQuery {
    contract: Option<String>,
    token_id: Option<String>,
    tx: Option<String>,
    address: Option<String>,
    standard: Option<String>,
    start: Option<i64>,
    kind: Events,
}

impl EventQuery {
    async fn new(db: &mut PgConnection, raw: EventFilter, kind: Events) -> Result<Self> {
        standard(raw.standard.as_deref(), !matches!(kind, Events::Transfers))?;
        Ok(Self {
            contract: raw
                .contract
                .as_deref()
                .map(|s| normalize_hex(s, 40))
                .transpose()?,
            token_id: raw.token_id.as_deref().map(uint256).transpose()?,
            tx: raw
                .tx
                .as_deref()
                .map(|s| normalize_hex(s, 64))
                .transpose()?,
            address: raw
                .address
                .as_deref()
                .map(|s| normalize_hex(s, 40))
                .transpose()?,
            standard: raw.standard,
            start: since(db, raw.days).await?,
            kind,
        })
    }

    fn filtered<'a>(&'a self, columns: &'static str) -> QueryBuilder<'a, Postgres> {
        let mut sql = QueryBuilder::new(columns);
        let trades = matches!(self.kind, Events::Trades);
        let source = if trades {
            " FROM nft_trades e"
        } else {
            " FROM token_transfers e"
        };
        sql.push(source);
        if self.standard.is_some() || !matches!(self.kind, Events::Transfers) {
            sql.push(" JOIN tokens t ON t.address = e.contract_address");
        }
        if self.start.is_some() {
            sql.push(" JOIN blocks b ON b.number = e.block_number");
        }
        sql.push(" WHERE TRUE");
        if !matches!(self.kind, Events::Transfers) {
            sql.push(" AND t.standard <> 'ERC-20'");
        }
        if matches!(self.kind, Events::Mints) {
            sql.push(" AND e.from_address = ").push_bind(ZERO);
        }
        if let Some(ref value) = self.contract {
            sql.push(" AND e.contract_address = ").push_bind(value);
        }
        if let Some(ref value) = self.standard {
            sql.push(" AND t.standard = ").push_bind(value);
        }
        if let Some(ref value) = self.token_id {
            sql.push(" AND e.token_id = ")
                .push_bind(value)
                .push("::text::numeric");
        }
        if let Some(ref value) = self.tx {
            sql.push(" AND e.tx_hash = ").push_bind(value);
        }
        if let Some(ref value) = self.address {
            let (from, to) = if trades {
                ("e.seller", "e.buyer")
            } else {
                ("e.from_address", "e.to_address")
            };
            sql.push(" AND (")
                .push(from)
                .push(" = ")
                .push_bind(value)
                .push(" OR ")
                .push(to)
                .push(" = ")
                .push_bind(value)
                .push(")");
        }
        if let Some(start) = self.start {
            sql.push(" AND b.timestamp >= ").push_bind(start);
        }
        sql
    }

    fn order(&self, reversed: bool) -> &'static str {
        match (self.kind, reversed) {
            (Events::Trades, false) => {
                " ORDER BY e.block_number DESC, e.log_index DESC, e.tx_hash DESC"
            }
            (Events::Trades, true) => " ORDER BY e.block_number, e.log_index, e.tx_hash",
            (_, false) => {
                " ORDER BY e.block_number DESC, e.log_index DESC, e.batch_index DESC, e.tx_hash DESC"
            }
            (_, true) => " ORDER BY e.block_number, e.log_index, e.batch_index, e.tx_hash",
        }
    }

    fn ordered_page<'a>(
        &'a self,
        columns: &'static str,
        slice: PageSlice,
    ) -> QueryBuilder<'a, Postgres> {
        // Join display metadata only for the page of events we return.
        let mut sql = self.filtered("WITH page AS MATERIALIZED (SELECT e.*");
        sql.push(self.order(slice.reversed))
            .push(" LIMIT ").push_bind(slice.limit)
            .push(" OFFSET ").push_bind(slice.offset)
            .push(") ").push(columns)
            .push(", EXISTS(SELECT FROM approved_token_profiles profile WHERE profile.address=t.address AND profile.has_logo) AS has_logo")
            .push(" FROM page e JOIN tokens t ON t.address = e.contract_address JOIN blocks b ON b.number = e.block_number");
        if matches!(self.kind, Events::Trades) {
            sql.push(" LEFT JOIN tokens p ON p.address = e.payment_token");
        }
        sql.push(self.order(false));
        sql
    }

    async fn page<T>(
        &self,
        db: &mut PgConnection,
        window: &Window,
        columns: &'static str,
    ) -> Result<(Vec<T>, i64)>
    where
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
    {
        let total = self
            .filtered("SELECT count(*)")
            .build_query_scalar()
            .fetch_one(&mut *db)
            .await?;
        let rows = if let Some(slice) = window.slice(total) {
            self.ordered_page(columns, slice)
                .build_query_as()
                .fetch_all(db)
                .await?
        } else {
            Vec::new()
        };
        Ok((rows, total))
    }
}

const TRANSFER_FIELDS: &str = r#"SELECT e.tx_hash AS hash, e.block_number, b.timestamp, e.log_index,
    e.batch_index, e.contract_address, t.standard, t.name, t.symbol, t.decimals,
    e.from_address AS "from", e.to_address AS "to", e.token_id::text, e.amount::text"#;
const TRADE_FIELDS: &str = "SELECT e.tx_hash AS hash, e.block_number, b.timestamp, e.log_index,
    e.marketplace, e.contract_address, t.name, t.symbol, t.standard, e.token_id::text, e.amount::text,
    e.seller, e.buyer, e.payment_token, e.payment_amount::text, p.symbol AS payment_symbol, p.decimals AS payment_decimals";

async fn transfer_page(
    cfg: Config,
    pagination: Pagination,
    filter: EventFilter,
    kind: Events,
) -> Result<Json<Page<Transfer>>> {
    let window = pagination.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let event = EventQuery::new(&mut db, filter, kind).await?;
    let (rows, total) = event.page(&mut db, &window, TRANSFER_FIELDS).await?;
    db.commit().await?;
    Ok(window.response(rows, total))
}

async fn transfers(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<EventFilter>,
) -> Result<Json<Page<Transfer>>> {
    transfer_page(cfg, page, filter, Events::Transfers).await
}

async fn nft_transfers(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<EventFilter>,
) -> Result<Json<Page<Transfer>>> {
    transfer_page(cfg, page, filter, Events::NftTransfers).await
}

async fn mints(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<EventFilter>,
) -> Result<Json<Page<Transfer>>> {
    transfer_page(cfg, page, filter, Events::Mints).await
}

async fn trades(
    State(cfg): State<Config>,
    Query(page): Query<Pagination>,
    Query(filter): Query<EventFilter>,
) -> Result<Json<Page<Trade>>> {
    let window = page.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let event = EventQuery::new(&mut db, filter, Events::Trades).await?;
    let (rows, total) = event.page(&mut db, &window, TRADE_FIELDS).await?;
    db.commit().await?;
    Ok(window.response(rows, total))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlowQuery {
    days: Option<String>,
    limit: Option<i64>,
    token_id: Option<String>,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Edge {
    from: String,
    to: String,
    amount: String,
    transfer_count: i64,
}

#[derive(Serialize)]
struct Flow {
    days: Option<i64>,
    edges: Vec<Edge>,
}

async fn flow(
    State(cfg): State<Config>,
    Path(address): Path<String>,
    Query(query): Query<FlowQuery>,
) -> Result<Json<Flow>> {
    let address = normalize_hex(&address, 40)?;
    let token_id = query.token_id.as_deref().map(uint256).transpose()?;
    let days = match query.days.as_deref() {
        None => Some(14),
        Some("all") => None,
        Some(n) => {
            Some(valid_days(n.parse().map_err(|_| {
                ApiError::BadRequest("Use all or 1 to 90 days")
            })?)?)
        }
    };
    let limit = query.limit.unwrap_or(30);
    if !(1..=100).contains(&limit) {
        return Err(ApiError::BadRequest("Use a flow limit between 1 and 100"));
    }
    let mut db = snapshot(&cfg.db).await?;
    if !has_transfers(&mut db, &address).await? {
        db.commit().await?;
        live_metadata(&cfg, &address).await?;
        return Ok(Json(Flow {
            days,
            edges: vec![],
        }));
    }
    let start = since(&mut db, days).await?;
    let edges = sqlx::query_as(r#"SELECT e.from_address AS "from", e.to_address AS "to", sum(e.amount)::text AS amount,
            count(*) AS transfer_count FROM token_transfers e JOIN blocks b ON b.number = e.block_number
        WHERE e.contract_address = $1 AND ($2::bigint IS NULL OR b.timestamp >= $2) AND ($3::text IS NULL OR e.token_id = $3::text::numeric)
        GROUP BY e.from_address, e.to_address ORDER BY sum(e.amount) DESC, transfer_count DESC, e.from_address, e.to_address
        LIMIT $4"#).bind(address).bind(start).bind(token_id).bind(limit).fetch_all(&mut *db).await?;
    db.commit().await?;
    Ok(Json(Flow { days, edges }))
}
