use crate::api::{ApiError, Config, Result, snapshot};
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};

mod discovery;
mod metrics;
pub use metrics::start;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/more/gas", get(metrics::gas))
        .route("/api/more/nodes", get(metrics::nodes))
        .route("/api/more/labels", get(discovery::labels))
        .route("/api/more/names", get(discovery::names))
        .route("/api/more/dex", get(discovery::dex))
}

async fn rpc(cfg: &Config, method: &str, params: Value) -> Option<Value> {
    let node = cfg.inspector.as_ref()?;
    node.rpc_response(method, params)
        .await
        .ok()?
        .get("result")
        .filter(|v| !v.is_null())
        .cloned()
}
fn quantity(v: &Value) -> Option<u64> {
    u64::from_str_radix(v.as_str()?.strip_prefix("0x")?, 16).ok()
}
