use crate::api::Config;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use serde_json::{Value, json};

mod auth;
mod proposals;
mod token_images;
pub type AdminResult<T> = Result<T, (StatusCode, String)>;

fn bad(msg: &str) -> (StatusCode, String) {
    (StatusCode::BAD_REQUEST, msg.to_owned())
}
fn conflict(msg: &str) -> (StatusCode, String) {
    (StatusCode::CONFLICT, msg.to_owned())
}
fn internal() -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "The operation could not be completed.".into(),
    )
}
fn unauthorized() -> (StatusCode, String) {
    (
        StatusCode::UNAUTHORIZED,
        "Sign in with a valid administrator account.".into(),
    )
}
fn forbidden() -> (StatusCode, String) {
    (
        StatusCode::FORBIDDEN,
        "Your role cannot run this operation.".into(),
    )
}
fn db(error: sqlx::Error) -> (StatusCode, String) {
    tracing::error!(db_code=?error.as_database_error().and_then(|e|e.code()),"administration database operation failed");
    internal()
}
fn domain(e: anyhow::Error) -> (StatusCode, String) {
    if e.downcast_ref::<sqlx::Error>().is_some() || e.downcast_ref::<reqwest::Error>().is_some() {
        return internal();
    }
    let message = e.to_string();
    let lower = message.to_ascii_lowercase();
    if [
        "stale",
        "conflict",
        "already",
        "changed",
        "claimed",
        "currently assigned",
        "version mismatch",
    ]
    .iter()
    .any(|s| lower.contains(s))
    {
        return conflict(&message);
    }
    if ["forbidden", "permission", "requires a human"]
        .iter()
        .any(|s| lower.contains(s))
    {
        return forbidden();
    }
    bad(&message)
}
pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/admin/session", get(auth::me))
        .route("/api/admin/login", post(auth::login))
        .route("/api/admin/logout", post(auth::logout))
        .route("/api/admin/setup", post(auth::setup))
        .route("/api/admin/op/{name}", post(human_call))
        .layer(DefaultBodyLimit::max(1536 * 1024))
}
pub async fn cli(cfg: &Config, args: &[String]) -> anyhow::Result<()> {
    anyhow::ensure!(
        args == ["bootstrap"],
        "Use admin bootstrap to generate the initial owner invitation."
    );
    let t = auth::bootstrap(cfg)
        .await
        .map_err(|(_, msg)| anyhow::anyhow!(msg))?;
    let origin = std::env::var("PROFILE_ORIGIN")?;
    println!("{}/admin/setup#{}", origin.trim_end_matches('/'), t);
    Ok(())
}
const REPORTS: &[&str] = &[
    "list_reports",
    "get_report_context",
    "claim_report",
    "add_report_note",
    "propose_report_action",
    "apply_report_action",
];
const PROFILES: &[&str] = &[
    "list_submissions",
    "get_submission_preview",
    "decide_submission",
    "propose_submission_decision",
];
const TOKEN_IMAGES: &[&str] = &[
    "list_indexed_tokens",
    "get_token_image",
    "publish_token_image",
    "delete_token_image",
];
const SETTINGS: &[&str] = &[
    "get_settings",
    "get_indexer_status",
    "test_rpc",
    "publish_branding",
    "restore_branding",
    "update_indexer",
    "update_policy",
];
fn required_role(name: &str) -> Option<u8> {
    Some(match name {
        "get_dashboard" | "get_indexer_status" | "get_operation_summary" => 0,
        "list_submissions"
        | "get_submission_preview"
        | "list_reports"
        | "get_report_context"
        | "claim_report"
        | "add_report_note"
        | "propose_report_action"
        | "apply_report_action"
        | "decide_submission"
        | "propose_submission_decision" => 1,
        "list_proposals"
        | "get_settings_proposal"
        | "list_admins"
        | "invite_admin"
        | "set_admin_enabled"
        | "get_audit"
        | "get_settings"
        | "list_indexed_tokens"
        | "get_token_image"
        | "publish_token_image"
        | "delete_token_image"
        | "test_rpc"
        | "publish_branding"
        | "restore_branding"
        | "update_indexer"
        | "update_policy"
        | "propose_settings_change"
        | "decide_settings_proposal" => 2,
        n if n.starts_with("mcp_manage_") => 2,
        _ => return None,
    })
}
async fn human_call(
    State(cfg): State<Config>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(args): Json<Value>,
) -> AdminResult<Json<Value>> {
    let u = auth::session(&cfg, &headers).await?;
    let level = match u.role.as_str() {
        "owner" => 2,
        "reviewer" => 1,
        _ => 0,
    };
    if level < required_role(&name).ok_or_else(|| bad("Unknown operation."))? {
        return Err(forbidden());
    }
    let actor = u.actor();
    if name.starts_with("mcp_manage_")
        || matches!(
            name.as_str(),
            "list_admins" | "invite_admin" | "set_admin_enabled"
        )
    {
        let id = log_start(&cfg, &actor, &name, &args).await?;
        let result = if name.starts_with("mcp_manage_") {
            crate::admin_mcp::management(&cfg, &actor, &name, &args).await
        } else {
            auth::accounts(&cfg, &u, &name, &args).await
        };
        log_finish(&cfg, id, &result).await?;
        return result.map(Json);
    }
    execute(&cfg, &actor, false, &name, &args).await.map(Json)
}
pub async fn mcp_call(
    cfg: &Config,
    connection_id: &str,
    name: &str,
    args: Value,
) -> AdminResult<Value> {
    if !(REPORTS.contains(&name)
        || PROFILES.contains(&name)
        || matches!(
            name,
            "get_indexer_status"
                | "get_operation_summary"
                | "get_settings"
                | "test_rpc"
                | "propose_settings_change"
        ))
    {
        return Err(forbidden());
    }
    execute(cfg, &format!("ai:{connection_id}"), true, name, &args).await
}
async fn log_start(cfg: &Config, actor: &str, name: &str, args: &Value) -> AdminResult<i64> {
    // Record identifiers only. Tool arguments can contain credentials, artwork and private evidence.
    let subject = [
        "report_id",
        "submission_id",
        "proposal_id",
        "id",
        "login",
        "address",
    ]
    .into_iter()
    .find_map(|k| args[k].as_str())
    .unwrap_or("")
    .chars()
    .take(100)
    .collect::<String>();
    sqlx::query_scalar("INSERT INTO admin_audit(actor,operation,status,subject) VALUES($1,$2,'started',$3) RETURNING id")
    .bind(actor).bind(name).bind(subject).fetch_one(&cfg.db).await.map_err(db)
}
async fn log_finish(cfg: &Config, id: i64, res: &AdminResult<Value>) -> AdminResult<()> {
    sqlx::query("UPDATE admin_audit SET status=$2 WHERE id=$1")
        .bind(id)
        .bind(match res {
            Ok(_) => "ok".into(),
            Err((code, _)) => format!("error_{}", code.as_u16()),
        })
        .execute(&cfg.db)
        .await
        .map_err(db)?;
    Ok(())
}
pub(crate) async fn execute(
    cfg: &Config,
    actor: &str,
    is_ai: bool,
    name: &str,
    args: &Value,
) -> AdminResult<Value> {
    if !args.is_object() {
        return Err(bad("Arguments must be a JSON object."));
    }
    let id = log_start(cfg, actor, name, args).await?;
    let result = if REPORTS.contains(&name) {
        crate::admin_reports::operation(cfg, actor, is_ai, name, args)
            .await
            .map_err(domain)
    } else if PROFILES.contains(&name) {
        crate::token_profile::review_operation(cfg, actor, name, args)
            .await
            .map_err(domain)
    } else if TOKEN_IMAGES.contains(&name) {
        token_images::operation(cfg, name, args).await
    } else if SETTINGS.contains(&name) {
        crate::admin_settings::operation(cfg, actor, name, args)
            .await
            .map_err(domain)
    } else if matches!(
        name,
        "list_proposals"
            | "get_settings_proposal"
            | "propose_settings_change"
            | "decide_settings_proposal"
    ) {
        proposals::run(cfg, actor, name, args).await
    } else if name == "get_dashboard" {
        dashboard(cfg).await
    } else if name == "get_audit" || name == "get_operation_summary" {
        history(cfg, name, args).await
    } else {
        Err(bad("Unknown operation."))
    };
    log_finish(cfg, id, &result).await?;
    result
}
async fn history(cfg: &Config, name: &str, args: &Value) -> AdminResult<Value> {
    let page = args["page"].as_i64().unwrap_or(1).clamp(1, 100_000);
    if name == "get_operation_summary" {
        let counts:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('operation',operation,'status',status,'count',count(*),'source',CASE WHEN actor LIKE 'ai:%' THEN 'AI' ELSE 'staff' END) FROM admin_audit WHERE occurred_at>=now()-interval '24 hours' GROUP BY operation,status,CASE WHEN actor LIKE 'ai:%' THEN 'AI' ELSE 'staff' END ORDER BY count(*) DESC LIMIT 100").fetch_all(&cfg.db).await.map_err(db)?;
        return Ok(json!({"last24Hours":counts}));
    }
    let mut rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'actor',actor,'operation',operation,'subject',subject,'status',status,'at',occurred_at) FROM admin_audit ORDER BY id DESC LIMIT 51 OFFSET $1").bind((page-1)*50).fetch_all(&cfg.db).await.map_err(db)?;
    let more = rows.len() > 50;
    rows.truncate(50);
    Ok(json!({"items":rows,"page":page,"hasMore":more}))
}
async fn dashboard(cfg: &Config) -> AdminResult<Value> {
    let queue:Value=sqlx::query_scalar("SELECT jsonb_build_object('submissions',count(*) FILTER(WHERE status='pending'),'oldestSubmission',min(created_at) FILTER(WHERE status='pending'),'profileProposals',count(*) FILTER(WHERE status='pending' AND review_proposal IS NOT NULL)) FROM token_profile_submissions WHERE chain_id=$1 AND genesis_hash=(SELECT value FROM explorer_meta WHERE key='genesis_hash')").bind(cfg.chain_id).fetch_one(&cfg.db).await.map_err(db)?;
    let proposal_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM admin_setting_proposals WHERE status='pending'")
            .fetch_one(&cfg.db)
            .await
            .map_err(db)?;
    let recent:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'kind',kind,'address',address,'category',category,'status',status,'updatedAt',updated_at) FROM report_cases WHERE chain_id=$1 AND genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash') ORDER BY updated_at DESC LIMIT 5").bind(cfg.chain_id).fetch_all(&cfg.db).await.map_err(db)?;
    let stats=sqlx::query_scalar::<_, Value>("SELECT jsonb_build_object('opened',count(*) FILTER(WHERE status IN ('open','reviewing','needs_info','proposed')),'proposed',count(*) FILTER(WHERE status='proposed'),'oldest',min(created_at) FILTER(WHERE status='open')) FROM report_cases WHERE chain_id=$1 AND genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash')").bind(cfg.chain_id).fetch_one(&cfg.db).await.map_err(db)?;
    let review_metrics:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('by',CASE WHEN e.actor LIKE 'ai:%' THEN 'AI' ELSE 'Staff' END,'decisions',count(*),'restored',count(*) FILTER(WHERE e.action='restore'),'medianHours',round((percentile_cont(0.5) WITHIN GROUP (ORDER BY extract(epoch FROM e.at-c.created_at)/3600))::numeric,1)) FROM report_events e JOIN report_cases c ON c.id=e.case_id WHERE e.operation='apply_report_action' AND c.chain_id=$1 AND c.genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash') AND e.at>=now()-interval '30 days' GROUP BY CASE WHEN e.actor LIKE 'ai:%' THEN 'AI' ELSE 'Staff' END ORDER BY 1").bind(cfg.chain_id).fetch_all(&cfg.db).await.map_err(db)?;
    Ok(
        json!({"reviewMetrics":review_metrics,"queue":queue,"reportStats":stats,"settingsProposals":proposal_count,"recentReports":recent}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_domain_action_has_an_explicit_human_role() {
        for name in REPORTS
            .iter()
            .chain(PROFILES)
            .chain(TOKEN_IMAGES)
            .chain(SETTINGS)
        {
            assert!(
                required_role(name).is_some(),
                "missing permission for {name}"
            );
        }
        assert_eq!(required_role("get_dashboard"), Some(0));
        assert_eq!(required_role("apply_report_action"), Some(1));
        for name in [
            "update_indexer",
            "mcp_manage_token",
            "set_admin_enabled",
            "decide_settings_proposal",
            "get_settings_proposal",
            "publish_token_image",
            "delete_token_image",
        ] {
            assert_eq!(required_role(name), Some(2), "{name}");
        }
        assert_eq!(required_role("arbitrary_command"), None);
    }
}
