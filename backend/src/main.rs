use std::env;

use anyhow::Context;
use tokio::net::TcpListener;

mod admin;
mod admin_mcp;
mod admin_reports;
mod admin_settings;
mod api;
mod assets;
mod blockchain;
mod blockchain_live;
mod inspector;
mod list_summary;
mod model;
mod more_contracts;
mod more_devtools;
mod more_explore;
mod more_services;
mod nft;
mod resources;
mod token_profile;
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
    let args: Vec<_> = env::args().skip(1).collect();
    let db = popcatscan::connect(&database_url).await?;
    if args.as_slice() == ["migrate"] || args.as_slice() == ["migrate", "--service-roles"] {
        sqlx::migrate!("./migrations").run(&db).await?;
        if args.len() == 2 {
            sqlx::raw_sql(include_str!("service_grants.sql"))
                .execute(&db)
                .await?;
        }
        return Ok(());
    }
    let config = api::Config {
        db,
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
    if args.first().is_some_and(|s| s == "admin") {
        return admin::cli(&config, &args[1..]).await;
    }
    if args.as_slice() == ["backfill-contract-abis"] {
        return blockchain_live::backfill_abis(&config).await;
    }
    token_profile::backfill_logos(&config).await?;
    if args.first().is_some_and(|s| s == "profile-review") {
        return token_profile::review(&config, &args[1..]).await;
    }
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let listener = TcpListener::bind(&bind)
        .await
        .with_context(|| format!("listen on {bind}"))?;
    tracing::info!(address = %listener.local_addr()?, "explorer API listening");
    blockchain_live::start_wallet_trace_index(&config);
    blockchain_live::start_verifier(&config);
    more_explore::start(&config);
    admin_settings::start(&config);
    admin_reports::start(&config);
    more_contracts::start(&config);
    axum::serve(listener, api::router(config)).await?;
    Ok(())
}
