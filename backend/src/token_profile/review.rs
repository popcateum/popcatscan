use super::{anchor, proof, uuid};
use crate::api::{ApiError, Config};
use anyhow::{Context, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::FromRow;

fn cli_error(error: ApiError) -> anyhow::Error {
    match error {
        ApiError::BadRequest(msg) => anyhow::anyhow!(msg),
        ApiError::Database(e) => e.into(),
        ApiError::Missing => anyhow::anyhow!("No matching indexed record"),
        ApiError::RpcUnavailable => anyhow::anyhow!("The configured RPC is unavailable"),
        ApiError::InvalidChainId => anyhow::anyhow!("Invalid network configuration"),
    }
}
#[derive(FromRow)]
struct Applicant {
    address: String,
    wallet: String,
    creation_tx_hash: Option<String>,
    message: String,
    signature: String,
}
const SCOPE: &str =
    "s.chain_id=$1 AND s.genesis_hash=(SELECT value FROM explorer_meta WHERE key='genesis_hash')";
const FIELDS: &str = "jsonb_build_object('id',s.id,'status',s.status,'address',s.address,'wallet',s.wallet,'authority',s.authority,'website',s.website,'description',s.description,'submittedAt',s.created_at,'proofBlockHash',s.proof_block_hash,'hasSubmittedLogo',s.logo_webp IS NOT NULL,'reviewedAt',s.reviewed_at,'reviewedBy',s.reviewed_by,'reason',s.decision_reason,'version',s.review_version,'proposal',s.review_proposal)";
pub(crate) async fn operation(
    cfg: &Config,
    actor: &str,
    name: &str,
    args: &Value,
) -> anyhow::Result<Value> {
    if name == "list_submissions" {
        let status = args["status"].as_str().unwrap_or("pending");
        ensure!(
            matches!(status, "pending" | "approved" | "rejected" | "all"),
            "Unknown review status"
        );
        let page = args["page"].as_i64().unwrap_or(1);
        ensure!((1..=100_000).contains(&page), "Invalid page");
        let mut items:Vec<Value>=sqlx::query_scalar(&format!("SELECT {FIELDS} FROM token_profile_submissions s WHERE {SCOPE} AND ($2='all' OR status=$2) ORDER BY created_at DESC,id LIMIT 31 OFFSET $3")).bind(cfg.chain_id).bind(status).bind((page-1)*30).fetch_all(&cfg.db).await?;
        let more = items.len() > 30;
        items.truncate(30);
        return Ok(json!({"items":items,"page":page,"hasMore":more}));
    }
    let id = uuid(args["submission_id"].as_str().unwrap_or("")).map_err(cli_error)?;
    if name == "get_submission_preview" {
        let (mut row,img,current,current_img):(Value,Option<Vec<u8>>,Option<Value>,Option<Vec<u8>>)=sqlx::query_as(&format!("SELECT {FIELDS},s.logo_webp,
        CASE WHEN p.address IS NULL THEN NULL ELSE jsonb_build_object('website',p.website,'description',p.description,'id',p.submission_id) END, old.logo_webp
        FROM token_profile_submissions s LEFT JOIN approved_token_profiles p ON p.address=s.address LEFT JOIN token_profile_submissions old ON old.id=p.logo_submission_id WHERE {SCOPE} AND s.id=$2::text::uuid")).bind(cfg.chain_id).bind(id).fetch_optional(&cfg.db).await?.context("Unknown submission")?;
        let image = |v: Option<Vec<u8>>| {
            v.map(|b| format!("data:image/webp;base64,{}", STANDARD.encode(b)))
        };
        row["image"] = json!(image(img));
        row["currentImage"] = json!(image(current_img));
        row["current"] = json!(current);
        return Ok(row);
    }
    ensure!(
        matches!(name, "decide_submission" | "propose_submission_decision"),
        "Unknown operation"
    );
    let decision = args["decision"].as_str().context("Select a decision")?;
    ensure!(
        matches!(decision, "approve" | "reject"),
        "Select approve or reject"
    );
    let reason = args["reason"].as_str().unwrap_or("").trim();
    ensure!(
        !reason.is_empty() && reason.len() <= 1500,
        "Provide a reason of up to 1500 bytes"
    );
    let key = args["idempotency_key"].as_str().unwrap_or("");
    ensure!((8..=120).contains(&key.len()), "Provide a request key");
    let version = args["expected_version"]
        .as_i64()
        .context("Provide the expected version")?;
    let digest = alloy_primitives::keccak256(format!("{name}{args}")).to_string();
    let mut tx = cfg.db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("profile:{actor}:{key}"))
        .execute(&mut *tx)
        .await?;
    if let Some((prior,result))=sqlx::query_as::<_,(String,Value)>("SELECT argument_hash,result FROM admin_profile_operations WHERE actor=$1 AND request_key=$2").bind(actor).bind(key).fetch_optional(&mut *tx).await?{
        ensure!(prior==digest,"Request key conflict");return Ok(result)
    }
    let row:Option<(String,i32)>=sqlx::query_as(&format!("SELECT status,review_version FROM token_profile_submissions s WHERE {SCOPE} AND id=$2::text::uuid FOR UPDATE")).bind(cfg.chain_id).bind(id).fetch_optional(&mut *tx).await?;
    let (status, previous) = row.context("Unknown submission")?;
    ensure!(
        status == "pending" && version == i64::from(previous),
        "Submission changed or already reviewed"
    );
    let resulting = if name == "propose_submission_decision" {
        sqlx::query("UPDATE token_profile_submissions SET review_version=review_version+1,review_proposal=jsonb_build_object('actor',$1::text,'decision',$2::text,'reason',$3::text) WHERE id=$4::text::uuid").bind(actor).bind(decision).bind(reason).bind(id).execute(&mut *tx).await?;
        "pending"
    } else {
        let a = anchor(cfg).await.map_err(cli_error)?;
        let mut approval = None;
        if decision == "approve" {
            let p:Applicant=sqlx::query_as("SELECT address,wallet,creation_tx_hash,message,signature FROM token_profile_submissions WHERE id=$1::text::uuid").bind(id).fetch_one(&mut *tx).await?;
            let (role, h) = tokio::time::timeout(
                std::time::Duration::from_secs(20),
                proof::authorize(
                    cfg,
                    &a,
                    &p.address,
                    &p.wallet,
                    p.creation_tx_hash.as_deref(),
                    &p.message,
                    &p.signature,
                ),
            )
            .await
            .context("Authorization check timed out")?
            .map_err(cli_error)?;
            let canonical: Option<String> =
                sqlx::query_scalar("SELECT hash FROM blocks WHERE hash=$1 FOR SHARE")
                    .bind(&a.hash)
                    .fetch_optional(&mut *tx)
                    .await?;
            ensure!(canonical.is_some(), "Verification block changed; retry");
            approval = Some((role, h));
        }
        let state = if approval.is_some() {
            "approved"
        } else {
            "rejected"
        };
        sqlx::query("UPDATE token_profile_submissions s SET status=$2,reviewed_at=clock_timestamp(),reviewed_by=$3,decision_reason=$4,review_version=review_version+1,approval_block_hash=$5,authority=coalesce($6,authority),logo_submission_id=CASE WHEN $2='approved' THEN CASE WHEN s.logo_webp IS NOT NULL THEN s.id ELSE (SELECT p.logo_submission_id FROM approved_token_profiles p WHERE p.address=s.address) END END WHERE s.id=$1::text::uuid")
        .bind(id).bind(state).bind(actor).bind(reason).bind(approval.as_ref().map(|a|&a.1)).bind(approval.as_ref().map(|a|a.0)).execute(&mut *tx).await?;
        state
    };
    let result = json!({"id":id,"status":resulting,"version":previous+1});
    sqlx::query("INSERT INTO admin_profile_operations VALUES($1,$2,$3,$4)")
        .bind(actor)
        .bind(key)
        .bind(digest)
        .bind(&result)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn review(cfg: &Config, args: &[String]) -> anyhow::Result<()> {
    match args {
        [cmd] if cmd == "list" => {
            let mut out = Vec::new();
            let mut page = 1;
            loop {
                let r = operation(cfg, "cli", "list_submissions", &json!({"page":page})).await?;
                out.extend_from_slice(r["items"].as_array().unwrap());
                if r["hasMore"] != true {
                    break;
                }
                page += 1;
            }
            println!("{}", serde_json::to_string_pretty(&out)?);
        }
        [cmd, id, ..]
            if (cmd == "show" && args.len() <= 3)
                || (matches!(cmd.as_str(), "approve" | "reject") && args.len() == 2) =>
        {
            let mut item = operation(
                cfg,
                "cli",
                "get_submission_preview",
                &json!({"submission_id":id}),
            )
            .await?;
            if cmd == "show" {
                if let Some(path) = args.get(2) {
                    use std::io::Write;
                    let data = item["image"]
                        .as_str()
                        .and_then(|s| s.strip_prefix("data:image/webp;base64,"))
                        .context("There is no submitted logo")?;
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(path)?
                        .write_all(&STANDARD.decode(data)?)?;
                }
                item.as_object_mut().unwrap().remove("image");
                item.as_object_mut().unwrap().remove("currentImage");
                println!("{}", serde_json::to_string_pretty(&item)?);
            } else {
                let args = json!({"submission_id":id,"decision":cmd,"reason":"Reviewed using the operator CLI","expected_version":item["version"],"idempotency_key":format!("cli-{cmd}-{id}")});
                let r = crate::admin::execute(cfg, "cli", false, "decide_submission", &args)
                    .await
                    .map_err(|(_, msg)| anyhow::anyhow!(msg))?;
                println!("{r}");
            }
        }
        _ => {
            anyhow::bail!("Use profile-review list | show ID [WEBP_PATH] | approve ID | reject ID")
        }
    }
    Ok(())
}
