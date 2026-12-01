use super::*;
use anyhow::{Context, bail, ensure};
use sqlx::Row;

const STATES: &[&str] = &[
    "open",
    "reviewing",
    "proposed",
    "needs_info",
    "resolved",
    "dismissed",
];
const ACTIONS: &[&str] = &[
    "warn",
    "hide_image",
    "hide_link",
    "request_info",
    "dismiss",
    "restore",
];
fn required<'a>(args: &'a Value, key: &str, limit: usize) -> anyhow::Result<&'a str> {
    let v = args[key].as_str().unwrap_or("").trim();
    ensure!(!v.is_empty() && v.len() <= limit, "Invalid {key}");
    Ok(v)
}
fn data_uri(mime: &str, bytes: Vec<u8>) -> Value {
    json!(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}
fn target_of(c: &Value) -> Target {
    Target {
        kind: c["kind"].as_str().unwrap_or("").into(),
        address: c["address"].as_str().unwrap_or("").into(),
        token_id: c["tokenId"].as_str().unwrap_or("").into(),
    }
}
fn current_scope_err(_: ApiError) -> anyhow::Error {
    anyhow::anyhow!("Cannot check this target on the current indexed chain")
}
pub async fn operation(
    cfg: &Config,
    actor: &str,
    ai: bool,
    tool: &str,
    args: &Value,
) -> anyhow::Result<Value> {
    let (genesis, block) = match network(cfg).await {
        Ok(info) => info,
        Err(ApiError::BadRequest(_)) if tool == "list_reports" => {
            return Ok(json!({"items":[],"page":1,"hasMore":false}));
        }
        Err(err) => return Err(current_scope_err(err)),
    };
    let mut db = cfg.db.begin().await?;
    if tool == "list_reports" {
        let state = args["status"].as_str().unwrap_or("all");
        ensure!(
            state == "all" || STATES.contains(&state),
            "Unknown report status"
        );
        let page = args["page"].as_i64().unwrap_or(1);
        ensure!((1..=1_000_000).contains(&page), "Invalid page");
        let mut rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'kind',kind,'address',address,'tokenId',token_id,'category',category,'status',status,'version',version,'action',action,'assignee',CASE WHEN $5::bool AND assignee IS DISTINCT FROM $6::text THEN NULL ELSE assignee END,'leaseUntil',lease_until,'createdAt',created_at,'updatedAt',updated_at,'reports',(SELECT count(*) FROM report_entries e WHERE e.case_id=c.id)) FROM report_cases c WHERE chain_id=$1 AND genesis=$2 AND ($3='all' OR status=$3) AND ($7='' OR kind=$7) AND ($8='' OR category=$8) AND ($9='' OR address=lower($9)) ORDER BY updated_at DESC,id LIMIT 26 OFFSET $4")
            .bind(cfg.chain_id).bind(&genesis).bind(state).bind((page-1)*25).bind(ai).bind(actor).bind(args["kind"].as_str().unwrap_or("")).bind(args["category"].as_str().unwrap_or("")).bind(args["address"].as_str().unwrap_or("")).fetch_all(&mut *db).await?;
        let more = rows.len() > 25;
        rows.truncate(25);
        db.commit().await?;
        return Ok(json!({"items":rows,"page":page,"hasMore":more}));
    }
    let id = required(args, "report_id", 36)?;
    ensure!(crate::token_profile::uuid(id).is_ok(), "Invalid report ID");
    let read = tool == "get_report_context";
    let mut previous_key = None;
    if !read {
        let key = required(args, "idempotency_key", 160)?;
        let digest = keccak256(format!("{tool}\n{args}")).to_string();
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,1272))")
            .bind(format!("{actor}/{key}"))
            .execute(&mut *db)
            .await?;
        let previous: Option<(String, Value)> = sqlx::query_as(
            "SELECT digest,result FROM report_operation_receipts WHERE actor=$1 AND request_key=$2",
        )
        .bind(actor)
        .bind(key)
        .fetch_optional(&mut *db)
        .await?;
        if let Some((stored, result)) = previous {
            ensure!(
                stored == digest,
                "Request key was used for different arguments"
            );
            return Ok(result);
        }
        previous_key = Some((key, digest));
    }
    let q=sqlx::query("SELECT jsonb_build_object('id',id,'kind',kind,'address',address,'tokenId',token_id,'category',category,'status',status,'version',version,'action',action,'reason',public_reason,'actionUntil',action_until,'leaseUntil',lease_until,'assignee',assignee,'createdAt',created_at,'updatedAt',updated_at,'proposal',proposal,'snapshot',snapshot) AS data, (assignee IS NOT NULL AND lease_until>clock_timestamp()) AS leased FROM report_cases WHERE id=$1::text::uuid AND chain_id=$2 AND genesis=$3 FOR UPDATE")
        .bind(id).bind(cfg.chain_id).bind(genesis).fetch_optional(&mut *db).await?.context("Unknown report")?;
    let mut case: Value = q.get("data");
    let leased = q.get::<Option<bool>, _>("leased").unwrap_or(false);
    let mine = leased && case["assignee"] == actor;
    let version = case["version"].as_i64().context("Missing case version")?;
    if ai && tool != "claim_report" {
        ensure!(mine, "Claim this report before reviewing it");
    }
    if read {
        let images = args["include_images"].as_bool().unwrap_or(false);
        let page = args["evidence_page"].as_i64().unwrap_or(1);
        ensure!((1..=1_000_000).contains(&page), "Invalid evidence page");
        let rows=sqlx::query("SELECT jsonb_build_object('id',id,'description',description,'submittedAt',created_at,'walletVerified',true,'proofMethod',proof_method,'verifiedAt',created_at,'url',evidence_url,'txHash',tx_hash,'blockNumber',block_number,'hasScreenshot',screenshot IS NOT NULL) AS data,wallet,email,
           (SELECT e0.id::text FROM report_entries e0 WHERE e0.case_id=e.case_id AND e0.wallet=e.wallet ORDER BY e0.created_at,e0.id LIMIT 1) AS alias
           FROM report_entries e WHERE case_id=$1::text::uuid ORDER BY created_at DESC,id LIMIT 51 OFFSET $2")
            .bind(id).bind((page-1)*50).fetch_all(&mut *db).await?;
        case["hasMoreEvidence"] = json!(rows.len() > 50);
        let mut ev = Vec::new();
        for row in rows.into_iter().take(50) {
            let mut entry: Value = row.get("data");
            if !ai {
                entry["wallet"] = json!(row.get::<String, _>("wallet"));
                entry["email"] = json!(row.get::<Option<String>, _>("email"));
            } else {
                let alias: String = row.get("alias");
                entry["reporter"] = json!(format!("reporter-{}", &alias[..12]));
            }
            ev.push(entry);
        }
        if images {
            let pick = args["evidence_id"]
                .as_str()
                .or_else(|| {
                    ev.iter()
                        .find(|e| e["hasScreenshot"] == true)
                        .and_then(|e| e["id"].as_str())
                })
                .map(str::to_owned);
            if let Some(selected) = pick.as_deref() {
                ensure!(
                    crate::token_profile::uuid(selected).is_ok(),
                    "Invalid evidence ID"
                );
                let image:Option<Vec<u8>>=sqlx::query_scalar("SELECT screenshot FROM report_entries WHERE case_id=$1::text::uuid AND id=$2::text::uuid AND screenshot IS NOT NULL")
                .bind(id).bind(selected).fetch_optional(&mut *db).await?;
                if let Some(bytes) = image {
                    let thumb = data_uri("image/webp", bytes);
                    if let Some(entry) = ev.iter_mut().find(|e| e["id"] == selected) {
                        entry["screenshot"] = thumb;
                    } else {
                        case["attachment"] = thumb;
                    }
                }
            }
        }
        case["evidence"] = json!(ev);
        if images {
            let media:Option<(Vec<u8>,String)>=sqlx::query_as("SELECT snapshot_image,snapshot_mime FROM report_cases WHERE id=$1::text::uuid AND snapshot_image IS NOT NULL").bind(id).fetch_optional(&mut *db).await?;
            if let Some((bytes, mime)) = media {
                case["snapshot"]["image"] = data_uri(&mime, bytes);
            }
        }
        case["events"]=json!(sqlx::query_scalar::<_,Value>("SELECT jsonb_build_object('actor',CASE WHEN $2::bool AND actor <> $3 THEN 'reviewer' ELSE actor END,'operation',operation,'action',action,'reason',reason,'version',version,'at',at) FROM report_events WHERE case_id=$1::text::uuid AND (NOT $2 OR operation <> 'add_report_note' OR actor=$3) ORDER BY id DESC LIMIT 100").bind(id).bind(ai).bind(actor).fetch_all(&mut *db).await?);
        if ai && case["proposal"].is_object() {
            case["proposal"]["actor"] = json!("reviewer");
        }
        db.commit().await?;
        if let Ok(now) = snapshot(cfg, &target_of(&case), &block).await {
            case["current"] = now.info;
        }
        return Ok(case);
    }
    ensure!(
        args["expected_version"].as_i64() == Some(version),
        "Report changed. Reload before applying this decision."
    );
    let mut state = case["status"].as_str().context("Invalid status")?;
    let previous_action = case["action"].as_str();
    let mut action = previous_action;
    let mut reason = case["reason"].as_str();
    let mut proposal = case["proposal"].clone();
    let mut record_action = None;
    let mut record_reason = None;
    let mut hours = None;
    let mut change_expiry = false;
    let mut release = false;
    match tool {
        "claim_report" => {
            ensure!(
                !leased || mine,
                "This report is currently assigned to another reviewer"
            );
            if state == "open" {
                state = "reviewing";
            }
            sqlx::query("UPDATE report_cases SET assignee=$2,lease_until=now()+interval '10 minutes' WHERE id=$1::text::uuid").bind(id).bind(actor).execute(&mut *db).await?;
        }
        "add_report_note" => {
            record_reason = Some(required(args, "reason", 2000)?);
        }
        "propose_report_action" | "apply_report_action" => {
            let what = required(args, "action", 30)?;
            ensure!(ACTIONS.contains(&what), "Unknown report action");
            ensure!(
                what != "hide_image" || case["kind"] != "contract",
                "This target has no displayed image"
            );
            ensure!(
                what != "hide_link"
                    || matches!(case["kind"].as_str(), Some("collection" | "token")),
                "Website restrictions apply to project profiles"
            );
            ensure!(
                what != "restore" || previous_action.is_some(),
                "No active action to restore"
            );
            let why = required(args, "reason", 1500)?;
            let temporary = matches!(what, "warn" | "hide_image" | "hide_link");
            if !args["hours"].is_null() {
                let n = args["hours"].as_i64().context("Invalid duration")?;
                ensure!(temporary && (1..=168).contains(&n), "Invalid duration");
                hours = Some(n);
            }
            record_action = Some(what);
            record_reason = Some(why);
            release = true;
            if tool == "propose_report_action" {
                proposal = json!({"action":what,"reason":why,"hours":hours,"actor":actor});
                state = "proposed";
            } else {
                if ai && temporary {
                    hours = Some(hours.unwrap_or(24));
                }
                if temporary {
                    let current = snapshot_on(cfg, &target_of(&case), &block, &mut db)
                        .await
                        .map_err(current_scope_err)?;
                    // An operator must inspect a changed source and supply the specific reviewed version.
                    let fingerprint = args["target_fingerprint"]
                        .as_str()
                        .or(case["snapshot"]["fingerprint"].as_str());
                    ensure!(
                        fingerprint == current.info["fingerprint"].as_str(),
                        "Target changed. Review the current evidence before applying."
                    );
                    ensure!(
                        what != "hide_link" || current.info["website"].as_str().is_some(),
                        "Target has no website to hide"
                    );
                    ensure!(
                        what != "hide_image" || current.image.is_some(),
                        "Target has no image to hide"
                    );
                    action = Some(what);
                    change_expiry = true;
                    state = "resolved";
                } else if what == "request_info" {
                    state = "needs_info";
                } else {
                    ensure!(
                        what != "dismiss" || previous_action.is_none(),
                        "Restore the prior action explicitly"
                    );
                    action = None;
                    change_expiry = true;
                    state = if what == "dismiss" {
                        "dismissed"
                    } else {
                        "resolved"
                    };
                }
                proposal = Value::Null;
                reason = Some(why);
            }
        }
        _ => bail!("Unknown report operation"),
    }
    let updated:Value=sqlx::query_scalar("UPDATE report_cases SET version=version+1,status=$2,action=$3,public_reason=$4,proposal=$5,action_until=CASE WHEN $6 THEN now()+$7::double precision*interval '1 hour' ELSE action_until END,assignee=CASE WHEN $8 THEN NULL ELSE assignee END,lease_until=CASE WHEN $8 THEN NULL ELSE lease_until END,updated_at=now() WHERE id=$1::text::uuid RETURNING jsonb_build_object('id',id,'version',version,'status',status,'action',action)")
        .bind(id).bind(state).bind(action).bind(reason).bind(proposal).bind(change_expiry).bind(hours.map(|n|n as f64)).bind(release).fetch_one(&mut *db).await?;
    sqlx::query("INSERT INTO report_events(case_id,actor,operation,action,reason,version) VALUES($1::text::uuid,$2,$3,$4,$5,$6)").bind(id).bind(actor).bind(tool).bind(record_action).bind(record_reason).bind(version+1).execute(&mut *db).await?;
    let (key, digest) = previous_key.context("Missing operation key")?;
    sqlx::query("INSERT INTO report_operation_receipts(actor,request_key,digest,result) VALUES($1,$2,$3,$4)").bind(actor).bind(key).bind(digest).bind(&updated).execute(&mut *db).await?;
    db.commit().await?;
    Ok(updated)
}
