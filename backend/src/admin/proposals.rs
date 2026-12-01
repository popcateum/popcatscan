use super::*;
use sqlx::Row;

pub(super) async fn run(cfg: &Config, actor: &str, name: &str, args: &Value) -> AdminResult<Value> {
    if name == "get_settings_proposal" {
        use base64::{Engine as _, engine::general_purpose::STANDARD};
        let id = args["proposal_id"]
            .as_str()
            .ok_or_else(|| bad("Missing proposal ID."))?;
        let mut values: Value =
            sqlx::query_scalar("SELECT arguments FROM admin_setting_proposals WHERE id::text=$1")
                .bind(id)
                .fetch_optional(&cfg.db)
                .await
                .map_err(db)?
                .ok_or_else(|| bad("Unknown proposal."))?;
        for field in ["siteLogo", "chainLogo", "favicon"] {
            if let Some(encoded) = values[field].as_str() {
                let bytes = STANDARD
                    .decode(encoded)
                    .ok()
                    .filter(|b| b.len() <= 131072)
                    .and_then(|b| crate::token_profile::sanitize_admin_logo(&b))
                    .ok_or_else(|| bad("This proposal contains an invalid image."))?;
                values[field] = json!(format!("data:image/webp;base64,{}", STANDARD.encode(bytes)));
            }
        }
        return Ok(values);
    }
    if name == "list_proposals" {
        let items:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'actor',actor,'operation',operation,'reason',reason,'status',status,'arguments',arguments-'siteLogo'-'chainLogo'-'favicon','assets',array_remove(ARRAY[CASE WHEN arguments?'siteLogo' THEN 'Site logo' END,CASE WHEN arguments?'chainLogo' THEN 'Chain logo' END,CASE WHEN arguments?'favicon' THEN 'Favicon' END],NULL),'at',created_at,'decidedBy',decided_by,'decisionReason',decision_reason) FROM admin_setting_proposals ORDER BY (status='pending') DESC,created_at DESC LIMIT 100").fetch_all(&cfg.db).await.map_err(db)?;
        return Ok(json!({"items":items}));
    }
    let reason = args["reason"].as_str().unwrap_or("").trim();
    if reason.is_empty() || reason.len() > 1500 {
        return Err(bad("Enter a reason of up to 1500 bytes."));
    }
    if name == "propose_settings_change" {
        let op = args["operation"].as_str().unwrap_or("");
        let fields: &[&str] = match op {
            "update_policy" => &[
                "reportsEnabled",
                "profilesEnabled",
                "logosEnabled",
                "retentionDays",
                "reportCategories",
            ],
            "update_indexer" => &["rpc", "confirmations", "pollSeconds", "startBlock"],
            "publish_branding" => &[
                "headerTitle",
                "displayName",
                "currencySymbol",
                "siteLogo",
                "chainLogo",
                "favicon",
            ],
            "restore_branding" => &["restoreRevision"],
            _ => return Err(bad("Unknown setting.")),
        };
        let arguments = &args["arguments"];
        let obj = arguments
            .as_object()
            .ok_or_else(|| bad("Provide settings."))?;
        if !arguments["expectedRevision"]
            .as_i64()
            .is_some_and(|v| v > 0)
            || obj.len() < 2
            || !obj
                .keys()
                .all(|k| k == "expectedRevision" || fields.contains(&k.as_str()))
        {
            return Err(bad("Provide the current revision and supported settings."));
        }
        let key = args["idempotency_key"]
            .as_str()
            .filter(|s| (8..=120).contains(&s.len()))
            .ok_or_else(|| bad("Provide a request key."))?;
        let ans:Option<String>=sqlx::query_scalar("INSERT INTO admin_setting_proposals AS p(actor,request_key,operation,arguments,reason) VALUES($1,$2,$3,$4,$5) ON CONFLICT(actor,request_key) DO UPDATE SET actor=excluded.actor WHERE p.arguments=excluded.arguments AND p.operation=excluded.operation AND p.reason=excluded.reason RETURNING id::text").bind(actor).bind(key).bind(op).bind(arguments).bind(reason).fetch_optional(&cfg.db).await.map_err(db)?;
        return Ok(json!({"id":ans.ok_or_else(||conflict("Request key conflict."))?}));
    }
    let id = args["proposal_id"]
        .as_str()
        .ok_or_else(|| bad("Missing proposal ID."))?;
    let decision = args["decision"]
        .as_str()
        .filter(|v| matches!(*v, "approve" | "reject"))
        .ok_or_else(|| bad("Select a decision."))?;
    if decision == "approve" {
        return crate::admin_settings::apply_proposal(cfg, actor, id, reason)
            .await
            .map_err(domain);
    }
    let mut tx = cfg.db.begin().await.map_err(db)?;
    let row=sqlx::query("SELECT operation,arguments,status FROM admin_setting_proposals WHERE id::text=$1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await.map_err(db)?.ok_or_else(||bad("Unknown proposal."))?;
    if row.get::<String, _>("status") != "pending" {
        return Err(conflict("Proposal already decided."));
    }
    let status = "rejected";
    sqlx::query("UPDATE admin_setting_proposals SET status=$2,decided_by=$3,decision_reason=$4,decided_at=now() WHERE id::text=$1").bind(id).bind(status).bind(actor).bind(reason).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(json!({"id":id,"status":status}))
}
