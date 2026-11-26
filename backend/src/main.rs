use std::env;

use anyhow::Context;
use tokio::net::TcpListener;

mod api;
mod assets;
mod blockchain;
mod blockchain_live;
mod inspector;
mod list_summary;
mod model;
mod resources;
mod wallet_feeds;
mod wallet_internal;
mod wallet_profile;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let database_url = env::var("DATABASE_URL")
        .context("set DATABASE_URL to your PostgreSQL connection string")?;
    let config = api::Config {
        db: popcatscan::connect(&database_url).await?,
        inspector: env::var("RPC_URL")
            .ok()
            .filter(|url| !url.trim().is_empty())
            .and_then(|url| {
                inspector::Inspector::new(&url)
                    .inspect_err(|_| {
                        tracing::warn!(
                            "invalid RPC configuration; live contract lookups are unavailable"
                        )
                    })
                    .ok()
            }),
        chain_id: env::var("CHAIN_ID")
            .unwrap_or_else(|_| "1".into())
            .parse()
            .context("invalid CHAIN_ID")?,
        chain_name: env::var("CHAIN_NAME").unwrap_or_else(|_| "Ethereum Mainnet".into()),
    };
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let listener = TcpListener::bind(&bind)
        .await
        .with_context(|| format!("listen on {bind}"))?;
    tracing::info!(address = %listener.local_addr()?, "explorer API listening");
    blockchain_live::start_wallet_trace_index(&config);
    axum::serve(listener, api::router(config)).await?;
    Ok(())
}
