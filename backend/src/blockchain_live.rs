use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::{Mutex, Semaphore};

use crate::api::{ApiError, Config, Pagination, Result, Window, normalize_hex, snapshot};

mod accounts;
mod header;
mod pending;
mod proxy;
mod read;
mod traces;
mod verification;
mod wallet_index;
pub(crate) use verification::{backfill_abis, start as start_verifier};

pub(crate) use wallet_index::start as start_wallet_trace_index;

pub fn router() -> Router<Config> {
    Router::new()
        .merge(verification::router())
        .merge(read::router())
        .route("/api/block/{hash}/header", get(header::get_header))
        .route("/api/estimate-transfer", get(estimate_transfer))
        .route("/api/blockchain/pending", get(pending_list))
        .route("/api/blockchain/internal", get(internal_list))
        .route("/api/blockchain/accounts", get(account_list))
        .route("/api/blockchain/verified", get(verified_list))
        .route("/api/blockchain/verified/{address}", get(verified_detail))
        .route(
            "/api/blockchain/verified/{address}/similar",
            get(similar_deployment),
        )
        .route(
            "/api/contract/{address}/implementation",
            get(proxy::implementation),
        )
}

#[derive(Deserialize)]
struct Options {
    block: Option<i64>,
    address: Option<String>,
}

struct Rows {
    items: Vec<Value>,
    status: &'static str,
    note: String,
    from: Option<i64>,
    to: Option<i64>,
}

impl Rows {
    fn new(status: &'static str, note: impl Into<String>) -> Self {
        Self {
            items: Vec::new(),
            status,
            note: note.into(),
            from: None,
            to: None,
        }
    }
    fn page(&self, window: &Window, address: Option<&str>) -> Json<Value> {
        if let Some(address) = address {
            let matching = self.items.iter().filter(|row| {
                row["from"].as_str() == Some(address) || row["to"].as_str() == Some(address)
            });
            let total = matching.clone().count() as i64;
            let items: Vec<_> = matching
                .skip(window.offset as usize)
                .take(window.size as usize)
                .collect();
            return response(window, total, &items, self);
        }
        let start = (window.offset as usize).min(self.items.len());
        let end = (start + window.size as usize).min(self.items.len());
        response(
            window,
            self.items.len() as i64,
            &self.items[start..end],
            self,
        )
    }
}

fn response<T: serde::Serialize>(
    window: &Window,
    total: i64,
    items: &[T],
    rows: &Rows,
) -> Json<Value> {
    Json(
        json!({"items":items,"total":total,"page":window.offset/window.size+1,
        "pageSize":window.size,"status":rows.status,"note":rows.note,
        "fromBlock":rows.from,"toBlock":rows.to}),
    )
}

#[derive(Clone, Copy, Debug)]
enum ReadError {
    Disabled,
    Unavailable,
}
type Read<T> = std::result::Result<T, ReadError>;

type SnapshotCache = HashMap<(i64, &'static str, Option<i64>), (Instant, Arc<Rows>)>;

struct Node {
    endpoint: std::sync::RwLock<Url>,
    client: Client,
    slots: Semaphore,
    cache: Mutex<SnapshotCache>,
}

static NODE: LazyLock<Option<Node>> = LazyLock::new(|| {
    let endpoint = Url::parse(std::env::var("RPC_URL").ok()?.trim()).ok()?;
    if !matches!(endpoint.scheme(), "http" | "https") {
        return None;
    }
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?;
    Some(Node {
        endpoint: std::sync::RwLock::new(endpoint),
        client,
        slots: Semaphore::new(3),
        cache: Mutex::new(HashMap::new()),
    })
});

pub(crate) async fn set_endpoint(url: Url) {
    if let Some(node) = NODE.as_ref() {
        *node.endpoint.write().expect("RPC endpoint lock") = url;
        node.cache.lock().await.clear();
    }
}

impl Node {
    async fn rpc_response(&self, method: &str, params: Value) -> Read<Value> {
        let endpoint = self.endpoint.read().expect("RPC endpoint lock").clone();
        let mut response = self
            .client
            .post(endpoint)
            .json(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| ReadError::Unavailable)?;
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| ReadError::Unavailable)? {
            if body.len() + chunk.len() > 12 * 1024 * 1024 {
                return Err(ReadError::Unavailable);
            }
            body.extend_from_slice(&chunk);
        }
        let reply: Value = serde_json::from_slice(&body).map_err(|_| ReadError::Unavailable)?;
        if reply["id"] != 1 {
            return Err(ReadError::Unavailable);
        }
        Ok(reply)
    }

    async fn rpc(&self, method: &str, params: Value) -> Read<Value> {
        let reply = self.rpc_response(method, params).await?;
        if let Some(err) = reply.get("error") {
            let msg = err["message"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
            return Err(
                if err["code"] == -32601
                    || msg.contains("not supported")
                    || msg.contains("method not found")
                {
                    ReadError::Disabled
                } else {
                    ReadError::Unavailable
                },
            );
        }
        reply.get("result").cloned().ok_or(ReadError::Unavailable)
    }
    async fn check_chain(&self, chain_id: i64) -> Read<()> {
        let actual = hex_i64(&self.rpc("eth_chainId", json!([])).await?)?;
        if actual == chain_id {
            Ok(())
        } else {
            Err(ReadError::Unavailable)
        }
    }
}

fn hex_i64(v: &Value) -> Read<i64> {
    v.as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .and_then(|s| i64::from_str_radix(s, 16).ok())
        .filter(|n| *n >= 0)
        .ok_or(ReadError::Unavailable)
}

fn decimal(v: &Value) -> Read<String> {
    use alloy_primitives::U256;
    let hex = v
        .as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .ok_or(ReadError::Unavailable)?;
    U256::from_str_radix(hex, 16)
        .map(|n| n.to_string())
        .map_err(|_| ReadError::Unavailable)
}

fn hex_id(v: &Value, digits: usize) -> Read<String> {
    normalize_hex(v.as_str().unwrap_or(""), digits).map_err(|_| ReadError::Unavailable)
}

async fn pending_list(
    State(cfg): State<Config>,
    Query(q): Query<Options>,
    Query(page): Query<Pagination>,
) -> Result<Json<Value>> {
    live(cfg, q, page, "pending").await
}
async fn internal_list(
    State(cfg): State<Config>,
    Query(q): Query<Options>,
    Query(page): Query<Pagination>,
) -> Result<Json<Value>> {
    live(cfg, q, page, "internal").await
}
async fn account_list(
    State(cfg): State<Config>,
    Query(q): Query<Options>,
    Query(page): Query<Pagination>,
) -> Result<Json<Value>> {
    live(cfg, q, page, "accounts").await
}

pub(crate) async fn demo_page(
    mut db: sqlx::Transaction<'_, sqlx::Postgres>,
    kind: &str,
    block: Option<i64>,
    address: Option<&str>,
    window: &Window,
) -> Result<Json<Value>> {
    let filter = "FROM blockchain_demo_rows WHERE kind=$1 AND ($2::bigint IS NULL OR (data->>'blockNumber')::bigint=$2)
        AND ($3::text IS NULL OR data->>'from'=$3 OR data->>'to'=$3)";
    let total: i64 = sqlx::query_scalar(&format!("SELECT count(*) {filter}"))
        .bind(kind)
        .bind(block)
        .bind(address)
        .fetch_one(&mut *db)
        .await?;
    let items: Vec<Value> = sqlx::query_scalar(&format!(
        "SELECT data {filter} ORDER BY position LIMIT $4 OFFSET $5"
    ))
    .bind(kind)
    .bind(block)
    .bind(address)
    .bind(window.size)
    .bind(window.offset)
    .fetch_all(&mut *db)
    .await?;
    db.commit().await?;
    Ok(response(
        window,
        total,
        &items,
        &Rows::new("ready", "Synthetic examples from the demo chain."),
    ))
}

async fn live(
    cfg: Config,
    q: Options,
    page: Pagination,
    kind: &'static str,
) -> Result<Json<Value>> {
    let window = page.window()?;
    let block = q.block;
    let address = q
        .address
        .as_deref()
        .map(|raw| normalize_hex(raw, 40))
        .transpose()?;
    let address = address.as_deref();
    if address.is_some() && kind != "internal" {
        return Err(ApiError::BadRequest(
            "Use an address filter on the internal calls list",
        ));
    }
    if block.is_some_and(|h| h < 0) || (block.is_some() && kind != "internal") {
        return Err(ApiError::BadRequest(
            "Use a nonnegative block height on the internal calls list",
        ));
    }
    let demo: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM explorer_meta WHERE key='data_mode' AND value='demo')",
    )
    .fetch_one(&cfg.db)
    .await?;
    if demo {
        return demo_page(snapshot(&cfg.db).await?, kind, block, address, &window).await;
    }
    let Some(node) = NODE.as_ref() else {
        return Ok(Rows::new(
            "unconfigured",
            "Set RPC_URL to connect this list to the network.",
        )
        .page(&window, address));
    };
    let key = (cfg.chain_id, kind, block);
    if let Some((expires, rows)) = node.cache.lock().await.get(&key)
        && *expires > Instant::now()
    {
        return Ok(rows.page(&window, address));
    }
    let Ok(_slot) = node.slots.try_acquire() else {
        return Ok(Rows::new(
            "unavailable",
            "The node query limit is busy. Retry shortly.",
        )
        .page(&window, address));
    };
    let fetch = async {
        node.check_chain(cfg.chain_id).await?;
        match kind {
            "pending" => pending::read(node).await,
            "internal" => traces::read(node, &cfg.db, block).await,
            _ => accounts::read(node, &cfg.db).await,
        }
    };
    let rows = match tokio::time::timeout(Duration::from_millis(5600), fetch).await {
        Ok(Ok(rows)) => rows,
        Ok(Err(ReadError::Disabled)) => Rows::new(
            "unsupported",
            "The configured RPC node does not expose the methods required for this list.",
        ),
        _ => Rows::new(
            "unavailable",
            "The configured node could not return a complete response. Retry shortly.",
        ),
    };
    // Cache the whole bounded trace result; count and paginate each address afterwards.
    let output = rows.page(&window, address);
    let ttl = match (rows.status, kind) {
        ("unavailable", _) => 1,
        (_, "pending") => 3,
        (_, "accounts") => 45,
        _ => 20,
    };
    let mut cache = node.cache.lock().await;
    let now = Instant::now();
    cache.retain(|_, (expiration, _)| *expiration > now);
    if cache.len() >= 24
        && let Some(key) = cache.iter().min_by_key(|(_, v)| v.0).map(|(k, _)| *k)
    {
        cache.remove(&key);
    }
    cache.insert(key, (now + Duration::from_secs(ttl), Arc::new(rows)));
    Ok(output)
}

#[derive(Deserialize)]
struct VerifiedQuery {
    q: Option<String>,
}

const VERIFIED_CANONICAL: &str = "FROM live_verified_contracts v JOIN blocks b ON (b.number, b.hash) = (v.block_number, v.block_hash)";
const VERIFIED_FIELDS: &str = "jsonb_build_object('address',address,'blockIndexed',true,'name',name,'compiler',compiler,'verifiedAt',extract(epoch FROM verified_at)::bigint,'blockNumber',block_number,'blockHash',block_hash,'codeHash',code_hash,'sourcePath',source_path,'matchType',CASE WHEN creation_tx_hash IS NULL THEN 'Runtime Match' ELSE 'Exact Match' END)";

pub(crate) async fn is_verified_contract(
    db: &mut sqlx::PgConnection,
    address: &str,
) -> Result<bool> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT EXISTS(SELECT {VERIFIED_CANONICAL} WHERE v.address=$1)"
    ))
    .bind(address)
    .fetch_one(db)
    .await?)
}

async fn verified_list(
    State(cfg): State<Config>,
    Query(q): Query<VerifiedQuery>,
    Query(page): Query<Pagination>,
) -> Result<Json<Value>> {
    let window = page.window()?;
    let search = q.q.unwrap_or_default().trim().to_ascii_lowercase();
    if search.len() > 128 {
        return Err(ApiError::BadRequest("Search accepts up to 128 characters"));
    }
    let filter = "WHERE $1='' OR strpos(lower(name),$1)>0 OR strpos(address,$1)>0 OR code_hash=$1 OR block_number::text=$1";
    let mut db = snapshot(&cfg.db).await?;
    let total = sqlx::query_scalar(&format!("SELECT count(*) {VERIFIED_CANONICAL} {filter}"))
        .bind(&search)
        .fetch_one(&mut *db)
        .await?;
    let items: Vec<Value> = sqlx::query_scalar(&format!("SELECT {VERIFIED_FIELDS} {VERIFIED_CANONICAL} {filter} ORDER BY verified_at DESC,address LIMIT $2 OFFSET $3"))
        .bind(&search).bind(window.size).bind(window.offset).fetch_all(&mut *db).await?;
    db.commit().await?;
    Ok(response(
        &window,
        total,
        &items,
        &Rows::new(
            "ready",
            "Source matches recorded against deployed runtime bytecode at the displayed verification block.",
        ),
    ))
}

// A source reference only. Never expose another deployment's ABI or mark the
// requested address verified based on its creation code alone.
async fn similar_deployment(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
) -> Result<Json<Value>> {
    let address = normalize_hex(&raw, 40)?;
    let record = sqlx::query_scalar::<_, Value>(&format!(
        "WITH deployment AS (
            SELECT t.input FROM more_contract_creations c JOIN transactions t ON t.hash=c.tx_hash
            WHERE c.address=$1 AND c.block_number=t.block_number AND t.to_address IS NULL AND t.status
            ORDER BY c.block_number DESC,t.transaction_index DESC LIMIT 1
         )
         SELECT jsonb_build_object('matchType','Similar Match','address',v.address,'name',v.name)
         {VERIFIED_CANONICAL}
         JOIN transactions original ON original.hash=v.creation_tx_hash
         CROSS JOIN deployment d
         WHERE v.address<>$1 AND v.creation_tx_hash IS NOT NULL
           AND (v.creation_prefix=left(d.input,66) OR length(v.creation_prefix)<66)
           AND CASE WHEN v.constructor_arguments='0x' THEN d.input=original.input
                    ELSE starts_with(d.input, left(original.input, 2-length(v.constructor_arguments)))
                      AND length(d.input)>length(original.input)-length(v.constructor_arguments)+2
                      AND (length(d.input)-length(original.input)) % 64=0
               END
         ORDER BY v.verified_at, v.address LIMIT 1"
    ))
    .bind(address)
    .fetch_optional(&cfg.db)
    .await?;
    Ok(Json(record.unwrap_or(Value::Null)))
}

#[derive(Deserialize)]
struct VerifiedDetailQuery {
    #[serde(default)]
    summary: bool,
}

async fn verified_detail(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Query(query): Query<VerifiedDetailQuery>,
) -> Result<Json<Value>> {
    let address = normalize_hex(&raw, 40)?;
    let detail = if query.summary {
        ""
    } else {
        " || jsonb_build_object('sources',sources,'settings',compiler_input->'settings','immutableValues',immutable_values,'abi',v.abi,'creationTxHash',creation_tx_hash,'constructorArguments',constructor_arguments)"
    };
    let record = sqlx::query_scalar(&format!(
        "SELECT {VERIFIED_FIELDS}{detail} {VERIFIED_CANONICAL} WHERE v.address=$1"
    ))
    .bind(address)
    .fetch_optional(&cfg.db)
    .await?
    .ok_or(ApiError::Missing)?;
    Ok(Json(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_internal_calls_before_counting_and_paging() {
        let mut rows = Rows::new("ready", "Selected block");
        rows.items = vec![
            json!({"id":1,"from":"a","to":"b"}),
            json!({"id":2,"from":"c","to":"c"}),
            json!({"id":3,"from":"b","to":"a"}),
            json!({"id":4,"from":"a","to":"a"}),
        ];
        let window = Window {
            page: 2,
            size: 1,
            offset: 1,
        };
        let page = rows.page(&window, Some("a")).0;
        assert_eq!(page["total"], 3);
        assert_eq!(page["items"][0]["id"], 3);
        assert_eq!(rows.page(&window, Some("c")).0["items"], json!([]));
        assert_eq!(rows.page(&window, None).0["total"], 4);
    }
}

#[derive(Deserialize)]
struct Estimate {
    from: String,
    to: String,
    wei: String,
}

// Only simulate plain native transfers. No arbitrary data, overrides or RPC methods.
async fn estimate_transfer(
    State(cfg): State<Config>,
    Query(q): Query<Estimate>,
) -> Result<Json<Value>> {
    use alloy_primitives::U256;
    let from = normalize_hex(&q.from, 40)?;
    let to = normalize_hex(&q.to, 40)?;
    let invalid = || ApiError::BadRequest("Use a positive uint256 amount in wei");
    if q.wei.len() > 78 || !q.wei.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    let amount = U256::from_str_radix(&q.wei, 10).map_err(|_| invalid())?;
    if amount.is_zero() {
        return Err(invalid());
    }
    let node = NODE.as_ref().ok_or(ApiError::RpcUnavailable)?;
    let _permit = node
        .slots
        .try_acquire()
        .map_err(|_| ApiError::RpcUnavailable)?;
    node.check_chain(cfg.chain_id)
        .await
        .map_err(|_| ApiError::RpcUnavailable)?;
    let estimate = node
        .rpc(
            "eth_estimateGas",
            json!([{"from":from,"to":to,"value":format!("{amount:#x}")},"latest"]),
        )
        .await
        .and_then(|v| hex_i64(&v))
        .map_err(|_| ApiError::RpcUnavailable)?;
    Ok(Json(json!({"gas":estimate})))
}
