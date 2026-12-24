use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, Transaction};

use crate::model::{Activity, Address, Block, Overview, Page, Tx};

#[derive(Clone)]
pub struct Config {
    pub db: PgPool,
    pub inspector: Option<std::sync::Arc<crate::inspector::Inspector>>,
    pub chain_id: i64,
    pub chain_name: String,
}

pub fn router(config: Config) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/indexing", get(indexing))
        .route("/api/overview", get(overview))
        .route("/api/blocks", get(blocks))
        .route("/api/block/{id}", get(block))
        .route("/api/block/{id}/transactions", get(block_transactions))
        .route("/api/transactions", get(transactions))
        .route("/api/native-transfers", get(native_transfers))
        .route("/api/tx/{hash}", get(transaction))
        .route("/api/address/{address}", get(address))
        .route(
            "/api/address/{address}/transactions",
            get(address_transactions),
        )
        .route("/api/search", get(search))
        .merge(crate::admin::router())
        .merge(crate::admin_reports::router())
        .merge(crate::admin_mcp::router())
        .merge(crate::admin_settings::router())
        .merge(crate::assets::router())
        .merge(crate::nft::router())
        .merge(crate::token_profile::router())
        .merge(crate::more_contracts::router())
        .merge(crate::more_devtools::router())
        .merge(crate::more_explore::router())
        .merge(crate::more_services::router())
        .merge(crate::blockchain::router())
        .merge(crate::blockchain_live::router())
        .merge(crate::wallet_profile::router())
        .merge(crate::wallet_feeds::router())
        .route(
            "/api/resources/network-summary",
            get(crate::list_summary::summary),
        )
        .route("/api/resources/stats", get(crate::resources::stats))
        .with_state(config)
}

pub(crate) type Result<T> = std::result::Result<T, ApiError>;

pub(crate) enum ApiError {
    BadRequest(&'static str),
    Missing,
    RpcUnavailable,
    Database(sqlx::Error),
    InvalidChainId,
}

impl From<sqlx::Error> for ApiError {
    fn from(value: sqlx::Error) -> Self {
        Self::Database(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::RpcUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Live contract lookup is temporarily unavailable",
            ),
            Self::Missing => (StatusCode::NOT_FOUND, "No matching indexed record"),
            Self::Database(e) => {
                tracing::error!(error = %e, "database request failed");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "The explorer database is unavailable",
                )
            }
            Self::InvalidChainId => {
                tracing::error!("invalid chain_id in explorer_meta");
                (StatusCode::INTERNAL_SERVER_ERROR, "Invalid chain metadata")
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

async fn health(State(config): State<Config>) -> Result<Json<Value>> {
    sqlx::query("SELECT 1").execute(&config.db).await?;
    Ok(Json(json!({ "status": "ok" })))
}

async fn indexing(State(config): State<Config>) -> Result<Json<Value>> {
    let state: Value = sqlx::query_scalar(
        "WITH bounds AS (SELECT
           (SELECT value::bigint FROM explorer_meta WHERE key='history_from') AS lower,
           (SELECT value::bigint FROM explorer_meta WHERE key='history_until') AS boundary,
           (SELECT value::bigint FROM explorer_meta WHERE key='start_block') AS anchor,
           (SELECT min(number) FROM blocks) AS first,
           (SELECT max(number) FROM blocks) AS last),
         progress AS (SELECT bounds.*,
           (SELECT max(number) FROM blocks WHERE number >= lower AND number < boundary) AS through
           FROM bounds)
         SELECT jsonb_build_object('chainId',$1::bigint,'indexedBlocks',total_blocks,
           'firstIndexedBlock',first,'latestIndexedBlock',last,'liveStartBlock',anchor,
           'fromGenesis',first IS NOT DISTINCT FROM 0::bigint AND total_blocks=last+1,
           'backfill',CASE WHEN boundary IS NOT NULL THEN jsonb_build_object(
             'from',lower,'to',boundary-1,'indexedThrough',through,
             'remainingBlocks',boundary-coalesce(through+1,lower)) END)
         FROM progress CROSS JOIN chain_totals",
    )
    .bind(config.chain_id)
    .fetch_one(&config.db)
    .await?;
    Ok(Json(state))
}

// Counts and page contents should see the same canonical chain even while the indexer replaces a fork.
pub(crate) async fn snapshot(db: &PgPool) -> Result<Transaction<'_, Postgres>> {
    let mut transaction = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *transaction)
        .await?;
    Ok(transaction)
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Pagination {
    page: Option<i64>,
    page_size: Option<i64>,
}

pub(crate) struct Window {
    pub(crate) page: i64,
    pub size: i64,
    pub offset: i64,
}

impl Pagination {
    pub fn window(self) -> Result<Window> {
        let page = self.page.unwrap_or(1);
        let size = self.page_size.unwrap_or(25);
        if page < 1 || !(1..=100).contains(&size) {
            return Err(ApiError::BadRequest(
                "Use page >= 1 and pageSize between 1 and 100",
            ));
        }
        let offset = (page - 1)
            .checked_mul(size)
            .ok_or(ApiError::BadRequest("Page number is too large"))?;
        Ok(Window { page, size, offset })
    }
}

pub(crate) struct PageSlice {
    pub limit: i64,
    pub offset: i64,
    pub reversed: bool,
}

impl Window {
    /// Read this page from the closer end of its stable sort order.
    pub fn slice(&self, total: i64) -> Option<PageSlice> {
        if self.offset >= total {
            return None;
        }
        let remaining = total - self.offset;
        let limit = self.size.min(remaining);
        let tail = remaining - limit;
        let reversed = tail < self.offset;
        Some(PageSlice {
            limit,
            offset: self.offset.min(tail),
            reversed,
        })
    }

    pub fn response<T>(&self, items: Vec<T>, total: i64) -> Json<Page<T>> {
        Json(Page {
            items,
            total,
            page: self.page,
            page_size: self.size,
        })
    }
}

fn has_hex_length(input: &str, digits: usize) -> bool {
    input.len() == 2 + digits
        && input.starts_with("0x")
        && input.as_bytes()[2..].iter().all(u8::is_ascii_hexdigit)
}

pub(crate) fn normalize_hex(raw: &str, digits: usize) -> Result<String> {
    let id = raw.trim().to_ascii_lowercase();
    if has_hex_length(&id, digits) {
        Ok(id)
    } else {
        Err(ApiError::BadRequest("Invalid hexadecimal address or hash"))
    }
}

fn is_height(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
}

pub(crate) const BLOCK_FIELDS: &str =
    "SELECT number, hash, parent_hash, timestamp, miner, gas_used, gas_limit,
    transaction_count, base_fee_per_gas::text, slot_number, block_access_list_hash,
    CASE WHEN transaction_count=0 THEN 0 ELSE
      (SELECT CASE WHEN count(t.gas_used)=blocks.transaction_count THEN sum(t.gas_used)::bigint END
       FROM transactions t WHERE t.block_number=blocks.number) END AS charged_gas FROM blocks";

async fn find_block(connection: &mut PgConnection, id: &str) -> Result<Block> {
    let mut query = QueryBuilder::new(BLOCK_FIELDS);
    if is_height(id) {
        let height = id
            .parse::<i64>()
            .map_err(|_| ApiError::BadRequest("Block number is too large"))?;
        query.push(" WHERE number = ").push_bind(height);
    } else {
        query
            .push(" WHERE hash = ")
            .push_bind(normalize_hex(id, 64)?);
    }
    query
        .build_query_as()
        .fetch_optional(connection)
        .await?
        .ok_or(ApiError::Missing)
}

async fn blocks_at_or_below(
    connection: &mut PgConnection,
    height: i64,
    limit: i64,
) -> Result<Vec<Block>> {
    Ok(sqlx::query_as(&format!(
        "{BLOCK_FIELDS} WHERE number <= $1 ORDER BY number DESC LIMIT $2"
    ))
    .bind(height)
    .bind(limit)
    .fetch_all(connection)
    .await?)
}

#[derive(sqlx::FromRow)]
struct BlockBounds {
    total: i64,
    first: Option<i64>,
    last: Option<i64>,
    prefix_last: Option<i64>,
    suffix_first: Option<i64>,
}

impl BlockBounds {
    /// Block numbers are unique. A span whose width equals its row count has no gaps.
    fn height_at(&self, offset: i64) -> Option<i64> {
        let (first, last) = (self.first?, self.last?);
        if offset >= self.total {
            return None;
        }
        if last - first == self.total - 1 {
            return Some(last - offset);
        }
        // While backfilling, the older prefix and the live suffix are separately contiguous.
        let (prefix_last, suffix_first) = (self.prefix_last?, self.suffix_first?);
        let suffix_len = last - suffix_first + 1;
        if prefix_last - first != self.total - suffix_len - 1 {
            return None;
        }
        if offset < suffix_len {
            Some(last - offset)
        } else {
            Some(prefix_last - (offset - suffix_len))
        }
    }
}

async fn block_page(db: &mut PgConnection, window: &Window) -> Result<(Vec<Block>, i64)> {
    let bounds: BlockBounds = sqlx::query_as(
        "WITH split AS (SELECT value::bigint AS height FROM explorer_meta WHERE key='history_until')
         SELECT total_blocks AS total,(SELECT min(number) FROM blocks) AS first,
         (SELECT max(number) FROM blocks) AS last,
         (SELECT max(number) FROM blocks WHERE number < (SELECT height FROM split)) AS prefix_last,
         (SELECT min(number) FROM blocks WHERE number >= (SELECT height FROM split)) AS suffix_first
         FROM chain_totals",
    ).fetch_one(&mut *db).await?;
    if window.offset >= bounds.total {
        return Ok((Vec::new(), bounds.total));
    }
    let height = match bounds.height_at(window.offset) {
        Some(height) => height,
        None => {
            // For irregular historical datasets, locate just the key in the primary index.
            let from_end = bounds.total - 1 - window.offset;
            let sql = if from_end < window.offset {
                "SELECT number FROM blocks ORDER BY number ASC LIMIT 1 OFFSET $1"
            } else {
                "SELECT number FROM blocks ORDER BY number DESC LIMIT 1 OFFSET $1"
            };
            sqlx::query_scalar(sql)
                .bind(from_end.min(window.offset))
                .fetch_one(&mut *db)
                .await?
        }
    };
    Ok((
        blocks_at_or_below(db, height, window.size).await?,
        bounds.total,
    ))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BlockDetails {
    #[serde(flatten)]
    block: Block,
    protocols: Vec<String>,
    previous_block: Option<i64>,
    next_block: Option<i64>,
}

async fn block(State(cfg): State<Config>, Path(id): Path<String>) -> Result<Json<BlockDetails>> {
    let mut db = snapshot(&cfg.db).await?;
    let record = find_block(&mut db, &id).await?;
    let protocols = crate::blockchain::protocols(&mut db, record.number, None).await?;
    let (previous_block, next_block) = sqlx::query_as(
        "SELECT (SELECT number FROM blocks WHERE number=$1),
                (SELECT number FROM blocks WHERE number=$2)",
    )
    .bind(record.number.checked_sub(1))
    .bind(record.number.checked_add(1))
    .fetch_one(&mut *db)
    .await?;
    db.commit().await?;
    Ok(Json(BlockDetails {
        block: record,
        protocols,
        previous_block,
        next_block,
    }))
}

async fn blocks(
    State(cfg): State<Config>,
    Query(query): Query<Pagination>,
) -> Result<Json<Page<Block>>> {
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let (items, total) = block_page(&mut db, &window).await?;
    db.commit().await?;
    Ok(window.response(items, total))
}

const TX_COLUMNS: &str = r#"t.hash, t.block_number, t.transaction_index, t.from_address AS "from",
    t.to_address AS "to", t.value::text, t.gas_price::text, t.gas, t.status, t.gas_used,
    b.timestamp, t.input, creation.address AS contract_address,
    created_token.name AS contract_token_name, created_token.symbol AS contract_token_symbol"#;

const TX_JOINS: &str = "JOIN blocks b ON b.number=t.block_number
    LEFT JOIN more_contract_creations creation ON creation.tx_hash=t.hash
        AND creation.block_number=t.block_number AND t.to_address IS NULL AND t.status IS TRUE
    LEFT JOIN tokens created_token ON created_token.address=creation.address";

#[derive(Copy, Clone, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum AddressDirection {
    #[default]
    All,
    In,
    Out,
    #[serde(rename = "self")]
    SelfTransfer,
}

#[derive(Deserialize)]
struct AddressOptions {
    #[serde(default)]
    direction: AddressDirection,
}

enum TxFilter<'a> {
    All,
    Address(&'a str, AddressDirection),
    Block(i64),
}

impl TxFilter<'_> {
    fn apply(&self, query: &mut QueryBuilder<'_, Postgres>) {
        match self {
            Self::All => {}
            Self::Block(number) => {
                query.push(" WHERE t.block_number = ").push_bind(*number);
            }
            Self::Address(address, AddressDirection::In) => {
                query
                    .push(" WHERE t.to_address = ")
                    .push_bind(address.to_string());
            }
            Self::Address(address, AddressDirection::Out) => {
                query
                    .push(" WHERE t.from_address = ")
                    .push_bind(address.to_string());
            }
            Self::Address(address, direction) => {
                let conjunction = if matches!(direction, AddressDirection::SelfTransfer) {
                    " AND t.to_address = "
                } else {
                    " OR t.to_address = "
                };
                query
                    .push(" WHERE t.from_address = ")
                    .push_bind(address.to_string())
                    .push(conjunction)
                    .push_bind(address.to_string());
            }
        }
    }
}

async fn tx_count(db: &mut PgConnection, filter: &TxFilter<'_>) -> Result<i64> {
    let mut query = QueryBuilder::new("SELECT count(*) FROM transactions t");
    filter.apply(&mut query);
    Ok(query.build_query_scalar().fetch_one(db).await?)
}

async fn tx_rows(
    db: &mut PgConnection,
    filter: &TxFilter<'_>,
    window: &Window,
    total: i64,
) -> Result<Vec<Tx>> {
    let Some(slice) = window.slice(total) else {
        return Ok(Vec::new());
    };
    let order = if slice.reversed { " ASC" } else { " DESC" };
    // Page index keys first so preceding transactions never need a block lookup or input data.
    let mut query = QueryBuilder::new(format!(
        "SELECT {TX_COLUMNS} FROM (SELECT t.block_number,t.transaction_index FROM transactions t"
    ));
    filter.apply(&mut query);
    query
        .push(" ORDER BY t.block_number")
        .push(order)
        .push(",t.transaction_index")
        .push(order)
        .push(" LIMIT ")
        .push_bind(slice.limit)
        .push(" OFFSET ")
        .push_bind(slice.offset)
        .push(") page JOIN transactions t USING (block_number,transaction_index) ")
        .push(TX_JOINS)
        .push(" ORDER BY t.block_number DESC,t.transaction_index DESC");
    Ok(query.build_query_as().fetch_all(db).await?)
}

async fn find_tx(db: &mut PgConnection, hash: &str) -> Result<Option<Tx>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {TX_COLUMNS} FROM transactions t {TX_JOINS} WHERE t.hash=$1"
    ))
    .bind(hash)
    .fetch_optional(db)
    .await?)
}

async fn transactions(
    State(cfg): State<Config>,
    Query(query): Query<Pagination>,
) -> Result<Json<Page<Tx>>> {
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let total = sqlx::query_scalar("SELECT total_transactions FROM chain_totals")
        .fetch_one(&mut *db)
        .await?;
    let items = tx_rows(&mut db, &TxFilter::All, &window, total).await?;
    db.commit().await?;
    Ok(window.response(items, total))
}

async fn block_transactions(
    State(cfg): State<Config>,
    Path(id): Path<String>,
    Query(query): Query<Pagination>,
) -> Result<Json<Page<Tx>>> {
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let block = find_block(&mut db, &id).await?;
    let items = tx_rows(
        &mut db,
        &TxFilter::Block(block.number),
        &window,
        block.transaction_count,
    )
    .await?;
    db.commit().await?;
    Ok(window.response(items, block.transaction_count))
}

#[derive(Deserialize)]
struct NativeFilter {
    address: Option<String>,
    tx: Option<String>,
}

async fn native_transfers(
    State(cfg): State<Config>,
    Query(q): Query<NativeFilter>,
    Query(page): Query<Pagination>,
) -> Result<Json<Page<Value>>> {
    let address = q
        .address
        .as_deref()
        .map(|v| normalize_hex(v, 40))
        .transpose()?;
    let hash = q.tx.as_deref().map(|v| normalize_hex(v, 64)).transpose()?;
    let w = page.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let filter =
        " FROM native_transfers n WHERE ($1::text IS NULL OR n.from_address=$1 OR n.to_address=$1)
                    AND ($2::text IS NULL OR n.tx_hash=$2)";
    let total = sqlx::query_scalar(&format!("SELECT count(*) {filter}"))
        .bind(&address)
        .bind(&hash)
        .fetch_one(&mut *db)
        .await?;
    let items = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('hash',n.tx_hash,'blockNumber',n.block_number,
        'logIndex',n.log_index,'from',n.from_address,'to',n.to_address,'amount',n.amount::text)
        {filter} ORDER BY block_number DESC,log_index DESC,tx_hash LIMIT $3 OFFSET $4"
    ))
    .bind(address)
    .bind(hash)
    .bind(w.size)
    .bind(w.offset)
    .fetch_all(&mut *db)
    .await?;
    db.commit().await?;
    Ok(w.response(items, total))
}

async fn transaction(
    State(cfg): State<Config>,
    Path(hash): Path<String>,
) -> Result<Json<crate::blockchain::Details<Tx>>> {
    let hash = normalize_hex(&hash, 64)?;
    let mut db = snapshot(&cfg.db).await?;
    let record = find_tx(&mut db, &hash).await?.ok_or(ApiError::Missing)?;
    let protocols = crate::blockchain::protocols(&mut db, record.block_number, Some(&hash)).await?;
    let system_label = system_label(&mut db, record.to.as_deref()).await?;
    db.commit().await?;
    Ok(Json(crate::blockchain::Details {
        record,
        protocols,
        system_label,
    }))
}

async fn system_label(db: &mut PgConnection, id: Option<&str>) -> Result<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT name FROM system_addresses WHERE address=$1")
            .bind(id)
            .fetch_optional(db)
            .await?,
    )
}

pub(crate) async fn find_address(
    db: &mut PgConnection,
    id: String,
    require_known: bool,
) -> Result<Address> {
    let count = tx_count(db, &TxFilter::Address(&id, AddressDirection::All)).await?;
    let verified_contract = crate::blockchain_live::is_verified_contract(db, &id).await?;
    let system_label = system_label(db, Some(&id)).await?;
    if require_known && count == 0 && !verified_contract && system_label.is_none() {
        let is_known: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM blocks WHERE miner = $1)
                    OR EXISTS(SELECT FROM native_transfers WHERE from_address=$1 OR to_address=$1)
                    OR EXISTS(SELECT 1 FROM token_transfers WHERE contract_address = $1)
                    OR EXISTS(SELECT 1 FROM token_transfers WHERE from_address = $1)
                    OR EXISTS(SELECT 1 FROM token_transfers WHERE to_address = $1)
                    OR EXISTS(SELECT FROM unnest(ARRAY['from','to','bridge','localToken','remoteToken',
                    'sender','paymaster','entryPoint','authority','delegate']) field
                    WHERE EXISTS(SELECT FROM blockchain_entries
                    WHERE data @> jsonb_build_object(field,$1::text)))",
        )
        .bind(&id)
        .fetch_one(&mut *db)
        .await?;
        if !is_known {
            return Err(ApiError::Missing);
        }
    }
    let token_standard = sqlx::query_scalar(
        "SELECT t.standard FROM tokens t WHERE t.address = $1
        AND EXISTS(SELECT 1 FROM token_transfers e WHERE e.contract_address = t.address)",
    )
    .bind(&id)
    .fetch_optional(db)
    .await?;
    Ok(Address {
        system_label,
        verified_contract,
        token_standard,
        address: id,
        transaction_count: count,
    })
}

async fn address(State(cfg): State<Config>, Path(raw): Path<String>) -> Result<Json<Address>> {
    let id = normalize_hex(&raw, 40)?;
    let mut db = snapshot(&cfg.db).await?;
    let address = find_address(&mut db, id, false).await?;
    db.commit().await?;
    Ok(Json(address))
}

async fn address_transactions(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Query(query): Query<Pagination>,
    Query(options): Query<AddressOptions>,
) -> Result<Json<Page<Tx>>> {
    let id = normalize_hex(&raw, 40)?;
    let window = query.window()?;
    let mut db = snapshot(&cfg.db).await?;
    let filter = TxFilter::Address(&id, options.direction);
    let total = tx_count(&mut db, &filter).await?;
    let items = tx_rows(&mut db, &filter, &window, total).await?;
    db.commit().await?;
    Ok(window.response(items, total))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

async fn search(
    State(cfg): State<Config>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>> {
    let id = query.q.trim().to_ascii_lowercase();
    let mut db = snapshot(&cfg.db).await?;
    let path = if has_hex_length(&id, 40) {
        let address = find_address(&mut db, id, true).await?;
        format!("/address/{}", address.address)
    } else if has_hex_length(&id, 64) {
        let is_tx: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM transactions WHERE hash = $1)")
                .bind(&id)
                .fetch_one(&mut *db)
                .await?;
        if is_tx {
            format!("/tx/{id}")
        } else {
            format!("/block/{}", find_block(&mut db, &id).await?.number)
        }
    } else if is_height(&id) {
        format!("/block/{}", find_block(&mut db, &id).await?.number)
    } else {
        return Err(ApiError::BadRequest(
            "Enter a block number, hash, or address",
        ));
    };
    db.commit().await?;
    Ok(Json(json!({ "path": path })))
}

async fn overview(State(cfg): State<Config>) -> Result<Json<Overview>> {
    let mut db = snapshot(&cfg.db).await?;
    let meta: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT key, value FROM explorer_meta WHERE key IN ('chain_id', 'chain_name', 'data_mode')",
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .collect();
    let chain_id = meta
        .get("chain_id")
        .map(|id| id.parse::<i64>())
        .transpose()
        .map_err(|_| ApiError::InvalidChainId)?
        .unwrap_or(cfg.chain_id);
    let brand_name: Option<String> = sqlx::query_scalar(
        "SELECT display_name FROM admin_brand_versions ORDER BY revision DESC LIMIT 1",
    )
    .fetch_one(&mut *db)
    .await?;
    let chain_name = brand_name
        .or_else(|| meta.get("chain_name").cloned())
        .unwrap_or(cfg.chain_name);
    let latest_blocks = blocks_at_or_below(&mut db, i64::MAX, 6).await?;
    let latest_block = latest_blocks.first().map(|block| block.number);
    let (total_blocks, total_transactions) =
        sqlx::query_as("SELECT total_blocks, total_transactions FROM chain_totals")
            .fetch_one(&mut *db)
            .await?;
    let asset_indexed_blocks = sqlx::query_scalar(
        "SELECT total_blocks - (SELECT count(*) FROM token_backfill_queue) FROM chain_totals",
    )
    .fetch_one(&mut *db)
    .await?;
    let latest_transactions = tx_rows(
        &mut db,
        &TxFilter::All,
        &Window {
            page: 1,
            size: 6,
            offset: 0,
        },
        total_transactions,
    )
    .await?;
    let gas_price_gwei = sqlx::query_scalar(
        "SELECT trim_scale(gas_price * 0.000000001)::text FROM transactions
        WHERE gas_price IS NOT NULL ORDER BY block_number DESC, transaction_index DESC LIMIT 1",
    )
    .fetch_optional(&mut *db)
    .await?;
    let history = sqlx::query_as::<_, Activity>(
        "WITH dates AS (
            SELECT (timezone('utc', now())::date - days)::date AS day
            FROM generate_series(0, 13) AS days
        )
        SELECT to_char(d.day, 'YYYY-MM-DD') AS date, coalesce(sum(b.transaction_count), 0)::bigint AS transactions
        FROM dates d LEFT JOIN blocks b
            ON b.timestamp >= extract(epoch FROM d.day::timestamp)::bigint
            AND b.timestamp < extract(epoch FROM (d.day + 1)::timestamp)::bigint
        GROUP BY d.day ORDER BY d.day",
    ).fetch_all(&mut *db).await?;
    db.commit().await?;
    Ok(Json(Overview {
        chain_id,
        chain_name,
        data_mode: meta
            .get("data_mode")
            .cloned()
            .unwrap_or_else(|| "empty".into()),
        latest_block,
        asset_indexed_blocks,
        total_blocks,
        total_transactions,
        gas_price_gwei,
        history,
        latest_blocks,
        latest_transactions,
    }))
}

#[cfg(test)]
mod pagination_tests {
    use super::{BlockBounds, Window};

    #[test]
    fn block_height_matches_rank_across_a_backfill_gap() {
        let bounds = BlockBounds {
            total: 7,
            first: Some(100),
            last: Some(203),
            prefix_last: Some(102),
            suffix_first: Some(200),
        };
        for (rank, height) in [203, 202, 201, 200, 102, 101, 100].into_iter().enumerate() {
            assert_eq!(bounds.height_at(rank as i64), Some(height));
        }
        assert_eq!(bounds.height_at(7), None);
        let sparse = BlockBounds { total: 6, ..bounds };
        assert_eq!(sparse.height_at(4), None);
        let complete = BlockBounds {
            total: 8_907_188,
            first: Some(0),
            last: Some(8_907_187),
            prefix_last: None,
            suffix_first: None,
        };
        assert_eq!(complete.height_at((356_000 - 1) * 25), Some(7_212));
    }

    #[test]
    fn nearest_end_slice_reproduces_forward_pages_including_a_short_last_page() {
        for size in 1..=8 {
            for total in 0..=39 {
                let rows: Vec<_> = (0..total).rev().collect();
                for page in 1..=total / size + 2 {
                    let offset = (page - 1) * size;
                    let window = Window { page, size, offset };
                    let expected: Vec<_> = rows
                        .iter()
                        .skip(offset as usize)
                        .take(size as usize)
                        .copied()
                        .collect();
                    let mut actual = Vec::new();
                    if let Some(slice) = window.slice(total) {
                        let mut source = rows.clone();
                        if slice.reversed {
                            source.reverse();
                        }
                        actual.extend(
                            source
                                .into_iter()
                                .skip(slice.offset as usize)
                                .take(slice.limit as usize),
                        );
                        if slice.reversed {
                            actual.reverse();
                        }
                    }
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}

#[cfg(test)]
mod contract_creation_tests {
    use super::{AddressDirection, TxFilter, Window, find_tx, tx_rows};
    use sqlx::Connection;

    #[tokio::test]
    #[ignore = "requires TEST_DATABASE_URL; uses only connection-local temporary tables"]
    async fn receipt_address_reaches_transaction_address_and_block_queries() {
        let mut db = sqlx::PgConnection::connect(&std::env::var("TEST_DATABASE_URL").unwrap())
            .await
            .unwrap();
        sqlx::raw_sql(
            "CREATE TEMP TABLE blocks(number bigint, timestamp bigint);
             CREATE TEMP TABLE transactions(hash text, block_number bigint, transaction_index bigint,
                from_address text, to_address text, value numeric, gas_price numeric, gas bigint,
                status boolean, gas_used bigint, input text);
             CREATE TEMP TABLE more_contract_creations(tx_hash text PRIMARY KEY, block_number bigint, address text);
             CREATE TEMP TABLE tokens(address text PRIMARY KEY, standard text, name text, symbol text);
             INSERT INTO blocks VALUES(42,1700000000);
             INSERT INTO transactions VALUES
                ('created',42,0,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('failed',42,1,'sender',NULL,0,1,100000,false,50000,'0x6000'),
                ('transfer',42,2,'sender','recipient',1,1,21000,true,21000,'0x'),
                ('unindexed',42,3,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('nft721',42,4,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('nft1155',42,5,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('unnamed',42,6,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('symbol-only',42,7,'sender',NULL,0,1,100000,true,50000,'0x6000'),
                ('name-only',42,8,'sender',NULL,0,1,100000,true,50000,'0x6000');
             INSERT INTO more_contract_creations VALUES
                ('created',42,'contract'),('failed',42,'invalid'),('transfer',42,'invalid'),
                ('nft721',42,'collection721'),('nft1155',42,'collection1155'),
                ('unnamed',42,'unknown'),('symbol-only',42,'symbol'),('name-only',42,'name');
             INSERT INTO tokens VALUES
                ('contract','ERC-20','Pop Token','POP'),('invalid','ERC-20','Wrong Token','WRONG'),
                ('collection721','ERC-721','Pop Cats','CATS'),('collection1155','ERC-1155','Pop Editions','EDIT'),
                ('symbol','ERC-20',NULL,'SYMBOL'),('name','ERC-721','Named Collection',NULL);",
        )
        .execute(&mut db)
        .await
        .unwrap();
        let tx = find_tx(&mut db, "created")
            .await
            .unwrap_or_else(|_| panic!("transaction query failed"))
            .unwrap();
        let json = serde_json::to_value(tx).unwrap();
        assert!(json["to"].is_null());
        assert_eq!(json["contractAddress"], "contract");
        assert_eq!(json["contractTokenName"], "Pop Token");
        assert_eq!(json["contractTokenSymbol"], "POP");
        for hash in ["failed", "transfer", "unindexed"] {
            let tx = find_tx(&mut db, hash)
                .await
                .unwrap_or_else(|_| panic!("transaction query failed"))
                .unwrap();
            assert!(tx.contract_address.is_none());
            assert!(tx.contract_token_name.is_none());
            assert!(tx.contract_token_symbol.is_none());
        }
        let window = Window {
            page: 1,
            size: 25,
            offset: 0,
        };
        for filter in [
            TxFilter::All,
            TxFilter::Block(42),
            TxFilter::Address("sender", AddressDirection::All),
        ] {
            let rows = tx_rows(&mut db, &filter, &window, 9)
                .await
                .unwrap_or_else(|_| panic!("transaction list query failed"));
            assert_eq!(rows.len(), 9);
            assert_eq!(
                rows.iter()
                    .filter(|tx| tx.contract_address.is_some())
                    .count(),
                6
            );
            for (hash, address, name, symbol) in [
                ("created", "contract", Some("Pop Token"), Some("POP")),
                ("nft721", "collection721", Some("Pop Cats"), Some("CATS")),
                (
                    "nft1155",
                    "collection1155",
                    Some("Pop Editions"),
                    Some("EDIT"),
                ),
                ("unnamed", "unknown", None, None),
                ("symbol-only", "symbol", None, Some("SYMBOL")),
                ("name-only", "name", Some("Named Collection"), None),
            ] {
                let tx = rows.iter().find(|tx| tx.hash == hash).unwrap();
                assert_eq!(tx.contract_address.as_deref(), Some(address));
                assert_eq!(tx.contract_token_name.as_deref(), name);
                assert_eq!(tx.contract_token_symbol.as_deref(), symbol);
            }
        }
    }
}
