use crate::api::Config;
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use popcatscan::operations_runtime::{self as runtime, Runtime};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
mod brand;
mod network;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/report-policy", get(public_report_policy))
        .route("/api/branding", get(public_brand))
        .route("/api/branding/assets/{digest}", get(asset))
}

async fn public_report_policy(State(cfg): State<Config>) -> crate::api::Result<Json<Value>> {
    Ok(Json(sqlx::query_scalar("SELECT jsonb_build_object('reportsEnabled',reports_enabled,'reportCategories',report_categories) FROM admin_policy WHERE id=1").fetch_one(&cfg.db).await?))
}

async fn public_brand(State(cfg): State<Config>) -> crate::api::Result<Json<Value>> {
    Ok(Json(brand::current(&cfg.db).await?))
}

async fn asset(
    State(cfg): State<Config>,
    Path(digest): Path<String>,
) -> crate::api::Result<Response> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(crate::api::ApiError::Missing);
    }
    let bytes: Vec<u8> = sqlx::query_scalar("SELECT image FROM admin_brand_assets WHERE digest=$1")
        .bind(digest)
        .fetch_optional(&cfg.db)
        .await?
        .ok_or(crate::api::ApiError::Missing)?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

fn expected(args: &Value) -> Result<i64> {
    args["expectedRevision"]
        .as_i64()
        .filter(|n| *n > 0)
        .context("A positive expectedRevision is required. Reload the settings.")
}

fn fields(args: &Value, allowed: &[&str]) -> Result<()> {
    let obj = args
        .as_object()
        .context("Settings must be a JSON object.")?;
    ensure!(
        obj.keys().any(|k| allowed.contains(&k.as_str())),
        "Select a setting to change."
    );
    ensure!(
        obj.keys().all(|k| allowed.contains(&k.as_str())
            || matches!(
                k.as_str(),
                "idempotency_key" | "reason" | "expectedRevision"
            )),
        "Unrecognized setting."
    );
    Ok(())
}

async fn policy(db: &PgPool) -> Result<Value> {
    Ok(sqlx::query_scalar("SELECT jsonb_build_object('revision',revision,'reportsEnabled',reports_enabled,'profilesEnabled',profiles_enabled,'logosEnabled',logos_enabled,'retentionDays',retention_days,'reportCategories',report_categories) FROM admin_policy WHERE id=1").fetch_one(db).await?)
}

async fn change_policy(tx: &mut Transaction<'_, Postgres>, args: &Value) -> Result<Value> {
    fields(
        args,
        &[
            "reportsEnabled",
            "profilesEnabled",
            "logosEnabled",
            "retentionDays",
            "reportCategories",
        ],
    )?;
    for field in ["reportsEnabled", "profilesEnabled", "logosEnabled"] {
        ensure!(
            args.get(field).is_none_or(Value::is_boolean),
            "Policy switches must be true or false."
        );
    }
    ensure!(
        args.get("retentionDays")
            .is_none_or(|v| v.as_i64().is_some_and(|n| (1..=730).contains(&n))),
        "Retention must be 1–730 days."
    );
    let categories = if let Some(v) = args.get("reportCategories") {
        let values = v.as_array().context("Unknown report categories.")?;
        ensure!(
            !values.is_empty() && values.len() <= 8,
            "Select one or more report categories."
        );
        let mut result = Vec::new();
        for item in values {
            let code = item
                .as_str()
                .filter(|s| {
                    matches!(
                        *s,
                        "phishing"
                            | "impersonation"
                            | "misleading"
                            | "abuse"
                            | "copyright"
                            | "privacy"
                            | "suspicious_activity"
                            | "other"
                    )
                })
                .context("Unknown report category.")?;
            ensure!(!result.contains(&code), "Duplicate report category.");
            result.push(code);
        }
        Some(result)
    } else {
        None
    };
    let result:Option<i64>=sqlx::query_scalar("UPDATE admin_policy SET reports_enabled=coalesce($2,reports_enabled),profiles_enabled=coalesce($3,profiles_enabled),
        logos_enabled=coalesce($4,logos_enabled),retention_days=coalesce($5,retention_days),report_categories=coalesce($6,report_categories),revision=revision+1 WHERE id=1 AND revision=$1 RETURNING revision")
        .bind(expected(args)?).bind(args["reportsEnabled"].as_bool()).bind(args["profilesEnabled"].as_bool()).bind(args["logosEnabled"].as_bool()).bind(args["retentionDays"].as_i64().map(|n|n as i32)).bind(categories).fetch_optional(&mut **tx).await?;
    let revision = result.context("Settings changed. Reload before applying changes.")?;
    Ok(json!({"revision":revision}))
}

pub async fn operation(cfg: &Config, actor: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "get_settings" => Ok(
            json!({"branding":brand::current(&cfg.db).await?,"brandHistory":brand::history(&cfg.db).await?,
            "policy":policy(&cfg.db).await?, "runtime":network::status(cfg).await?, "rpcCandidates":runtime::endpoints()?.into_keys().collect::<Vec<_>>(),
            "defaults":{"chainName":cfg.chain_name,"currencySymbol":std::env::var("CURRENCY_SYMBOL").unwrap_or_else(|_|"ETH".into())},
            "origin":std::env::var("PROFILE_ORIGIN").ok().and_then(|raw|reqwest::Url::parse(&raw).ok()).filter(|url|matches!(url.scheme(),"https"|"http") && url.host().is_some()).map(|url|url.origin().ascii_serialization()),"history":sqlx::query_scalar::<_,Value>("SELECT jsonb_build_object('at',created_at,'actor',actor,'operation',operation,'previous',previous,'published',published) FROM admin_setting_changes ORDER BY id DESC LIMIT 25").fetch_all(&cfg.db).await?}),
        ),
        "publish_branding" | "restore_branding" | "update_policy" | "update_indexer" => {
            let runtime = preflight(cfg, name, args).await?;
            let mut tx = cfg.db.begin().await?;
            let result = mutate(&mut tx, actor, name, args, runtime).await?;
            tx.commit().await?;
            Ok(result)
        }
        "get_indexer_status" => network::status(cfg).await,
        "test_rpc" => {
            network::test(
                cfg,
                args["rpc"]
                    .as_str()
                    .context("Select a registered RPC endpoint.")?,
            )
            .await
        }
        _ => anyhow::bail!("Unknown settings operation."),
    }
}

pub fn start(cfg: &Config) {
    network::start(cfg)
}

async fn preflight(cfg: &Config, name: &str, args: &Value) -> Result<Option<Runtime>> {
    if name == "update_indexer" {
        return Ok(Some(network::prepare(cfg, args).await?));
    }
    Ok(None)
}

async fn state(tx: &mut Transaction<'_, Postgres>, name: &str) -> Result<Value> {
    let sql = match name {
        "update_policy" => "SELECT to_jsonb(p)-'id' FROM admin_policy p WHERE id=1 FOR UPDATE",
        "update_indexer" => "SELECT to_jsonb(r)-'id' FROM admin_runtime r WHERE id=1 FOR UPDATE",
        "publish_branding" | "restore_branding" => {
            "SELECT to_jsonb(b)-'actor'-'created_at' FROM admin_brand_versions b ORDER BY revision DESC LIMIT 1"
        }
        _ => anyhow::bail!("Unknown settings operation."),
    };
    Ok(sqlx::query_scalar(sql).fetch_one(&mut **tx).await?)
}

async fn mutate(
    tx: &mut Transaction<'_, Postgres>,
    actor: &str,
    name: &str,
    args: &Value,
    runtime: Option<Runtime>,
) -> Result<Value> {
    if matches!(name, "publish_branding" | "restore_branding") {
        sqlx::query("SELECT pg_advisory_xact_lock(7703521)")
            .execute(&mut **tx)
            .await?;
    }
    let previous = state(tx, name).await?;
    let result = match name {
        "update_policy" => change_policy(tx, args).await?,
        "update_indexer" => {
            network::update(tx, runtime.context("RPC validation required.")?).await?
        }
        "publish_branding" | "restore_branding" => brand::publish(tx, actor, name, args).await?,
        _ => anyhow::bail!("Unknown settings operation."),
    };
    let published = state(tx, name).await?;
    sqlx::query(
        "INSERT INTO admin_setting_changes(actor,operation,previous,published) VALUES($1,$2,$3,$4)",
    )
    .bind(actor)
    .bind(name)
    .bind(previous)
    .bind(published)
    .execute(&mut **tx)
    .await?;
    Ok(result)
}

pub async fn apply_proposal(cfg: &Config, actor: &str, id: &str, reason: &str) -> Result<Value> {
    // The proposal payload is immutable. Perform the external RPC read before acquiring the row lock.
    let (operation,arguments,proposer):(String,Value,String)=sqlx::query_as("SELECT operation,arguments,actor FROM admin_setting_proposals WHERE id::text=$1 AND status='pending'")
        .bind(id).fetch_optional(&cfg.db).await?.context("Unknown or already decided proposal.")?;
    let runtime = preflight(cfg, &operation, &arguments).await?;
    let mut tx = cfg.db.begin().await?;
    if let Some(connection) = proposer.strip_prefix("ai:") {
        let active:Option<bool>=sqlx::query_scalar("SELECT p.enabled AND c.enabled AND c.expires_at>now() AND 'settings:propose'=ANY(c.scopes) FROM mcp_policy p,mcp_connections c WHERE c.id::text=$1 FOR SHARE OF p,c")
            .bind(connection).fetch_optional(&mut *tx).await?;
        ensure!(
            active == Some(true),
            "Originating connection is expired or its permission changed."
        );
    }
    let claimed=sqlx::query("UPDATE admin_setting_proposals SET status='approved',decided_at=now(),decided_by=$2,decision_reason=$3 WHERE id::text=$1 AND status='pending'")
        .bind(id).bind(actor).bind(reason).execute(&mut *tx).await?;
    ensure!(claimed.rows_affected() == 1, "Proposal already decided.");
    let result = mutate(&mut tx, actor, &operation, &arguments, runtime).await?;
    tx.commit().await?;
    Ok(json!({"id":id,"status":"approved","result":result}))
}
