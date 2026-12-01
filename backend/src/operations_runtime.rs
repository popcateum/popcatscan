//! Desired runtime configuration and process acknowledgements shared by API and indexer.
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use std::{collections::BTreeMap, env};

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Runtime {
    pub revision: i64,
    pub rpc: String,
    pub confirmations: Option<i64>,
    pub poll_seconds: Option<i64>,
    pub start_block: Option<i64>,
}

pub async fn desired(db: &PgPool) -> Result<Runtime> {
    Ok(sqlx::query_as(
        "SELECT revision,rpc,confirmations,poll_seconds,start_block FROM admin_runtime WHERE id=1",
    )
    .fetch_one(db)
    .await?)
}

pub fn endpoints() -> Result<BTreeMap<String, String>> {
    let mut configured: BTreeMap<String, String> = match env::var("POPCATSCAN_RPC_ENDPOINTS") {
        Ok(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw)
            .map_err(|_| anyhow::anyhow!("Invalid RPC candidate configuration."))?,
        _ => BTreeMap::new(),
    };
    ensure!(configured.len() <= 32, "Too many RPC candidates.");
    configured.remove("default");
    if let Ok(url) = env::var("RPC_URL")
        && !url.trim().is_empty()
    {
        configured.insert("default".into(), url);
    }
    for (name, url) in &configured {
        ensure!(
            !name.is_empty()
                && name.len() <= 64
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')),
            "Invalid RPC alias."
        );
        let u = reqwest::Url::parse(url)
            .ok()
            .context("Invalid RPC candidate URL.")?;
        ensure!(
            matches!(u.scheme(), "http" | "https") && u.host().is_some() && u.fragment().is_none(),
            "Invalid RPC candidate URL."
        );
    }
    Ok(configured)
}

pub async fn acknowledge(
    db: &PgPool,
    service: &str,
    runtime: &Runtime,
    failure: Option<&str>,
) -> Result<()> {
    sqlx::query("INSERT INTO admin_runtime_status(service, revision,rpc,confirmations,poll_seconds,start_block,error)
        VALUES($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(service) DO UPDATE SET
        applied_at=CASE WHEN admin_runtime_status.revision<>excluded.revision THEN clock_timestamp() ELSE admin_runtime_status.applied_at END,
        revision=excluded.revision,rpc=excluded.rpc,confirmations=excluded.confirmations,poll_seconds=excluded.poll_seconds,
        start_block=excluded.start_block,error=excluded.error,seen_at=clock_timestamp()")
        .bind(service).bind(runtime.revision).bind(&runtime.rpc).bind(runtime.confirmations).bind(runtime.poll_seconds)
        .bind(runtime.start_block).bind(failure).execute(db).await?;
    Ok(())
}
