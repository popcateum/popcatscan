use crate::api::{ApiError, Config, Result, normalize_hex};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{sync::LazyLock, time::Duration};
mod similarity;
pub use similarity::start;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/contract-tools/search", get(search))
        .route("/api/contract-tools/similar", get(similarity::search))
        .route("/api/contract-tools/vyper", post(vyper))
        .layer(DefaultBodyLimit::max(640 * 1024))
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Search {
    q: String,
    address: String,
    deployer: String,
    compiler: String,
    min_block: Option<i64>,
    max_block: Option<i64>,
    from_time: Option<i64>,
    to_time: Option<i64>,
    page: Option<i64>,
}

async fn search(State(cfg): State<Config>, Query(s): Query<Search>) -> Result<Json<Value>> {
    let q = s.q.trim();
    let page = s.page.unwrap_or(1);
    let lo = s.min_block.unwrap_or(0);
    let hi = s.max_block.unwrap_or(i64::MAX);
    if q.len() > 240
        || s.compiler.len() > 64
        || !(1..=1_000_000).contains(&page)
        || lo < 0
        || hi < lo
        || s.from_time
            .zip(s.to_time)
            .is_some_and(|(start, end)| start > end)
    {
        return Err(ApiError::BadRequest(
            "Invalid search text, deployment range or page.",
        ));
    }
    let addr = if s.address.trim().is_empty() {
        String::new()
    } else {
        normalize_hex(s.address.trim(), 40)?
    };
    let deployer = if s.deployer.trim().is_empty() {
        String::new()
    } else {
        normalize_hex(s.deployer.trim(), 40)?
    };
    let rows:Vec<Value>=sqlx::query_scalar(
        "SELECT jsonb_build_object('address',v.address,'name',v.name,'compiler',v.compiler,'block',v.block_number,
        'deployer',c.deployer,'creationBlock',c.block_number,'createdAt',created.timestamp,
        'file',coalesce(hit.path,v.source_path),'excerpt',hit.excerpt,'verifiedAt',extract(epoch from v.verified_at)::bigint)
        FROM live_verified_contracts v JOIN blocks b ON (b.number,b.hash)=(v.block_number,v.block_hash)
        LEFT JOIN LATERAL (SELECT d.deployer,d.block_number FROM more_contract_creations d
            WHERE d.address=v.address AND d.block_number<=v.block_number ORDER BY d.block_number DESC LIMIT 1) c ON true
        LEFT JOIN blocks created ON created.number=c.block_number
        LEFT JOIN LATERAL (SELECT f.key AS path,
          substr(f.value,greatest(position(lower($1) in lower(f.value))-60,1),200) AS excerpt
          FROM jsonb_each_text(v.sources) f WHERE $1<>'' AND strpos(lower(f.value),lower($1))>0
          ORDER BY (f.key=v.source_path) DESC, f.key LIMIT 1) hit ON true
        WHERE ($1='' OR hit.path IS NOT NULL OR strpos(lower(v.name),lower($1))>0 OR v.address=lower($1))
        AND ($2='' OR v.address=$2) AND strpos(lower(v.compiler),lower($3))>0
        AND ($4::bigint IS NULL OR c.block_number >= $4) AND ($5::bigint IS NULL OR c.block_number <= $5)
        AND ($7='' OR c.deployer=$7) AND ($8::bigint IS NULL OR created.timestamp >= $8) AND ($9::bigint IS NULL OR created.timestamp < $9)
        ORDER BY v.verified_at DESC,v.address LIMIT 26 OFFSET $6")
        .bind(q).bind(addr).bind(s.compiler.trim()).bind(s.min_block).bind(s.max_block).bind((page-1)*25).bind(deployer).bind(s.from_time).bind(s.to_time)
        .fetch_all(&cfg.db).await?;
    let has_more = rows.len() > 25;
    Ok(Json(
        json!({"items":rows.into_iter().take(25).collect::<Vec<_>>(),"hasMore":has_more,"page":page}),
    ))
}

#[derive(Deserialize)]
struct VyperInput {
    version: String,
    source: String,
}
static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(36))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
});
async fn vyper(
    Json(input): Json<VyperInput>,
) -> std::result::Result<Json<Value>, (StatusCode, Json<Value>)> {
    let bad = |s, m: &str| (s, Json(json!({"error":m})));
    if !matches!(input.version.as_str(), "0.4.2" | "0.4.3")
        || input.source.trim().is_empty()
        || input.source.len() > 98304
    {
        return Err(bad(
            StatusCode::BAD_REQUEST,
            "Select a supported Vyper version and enter up to 96 KiB of source.",
        ));
    }
    let down = || {
        bad(
            StatusCode::SERVICE_UNAVAILABLE,
            "The Vyper compiler is unavailable. Try again shortly.",
        )
    };
    let url = std::env::var("COMPILER_URL").map_err(|_| down())?;
    let response = CLIENT
        .post(format!("{}/vyper", url.trim_end_matches('/')))
        .json(&json!({"version":input.version,"source":input.source}))
        .send()
        .await
        .map_err(|_| down())?;
    let status = response.status();
    let body = response.json::<Value>().await.map_err(|_| down())?;
    if !status.is_success() {
        return Err((status, Json(body)));
    }
    Ok(Json(body))
}
