use anyhow::{Context, ensure};
use serde_json::Value;
use sqlx::FromRow;

use super::{anchor, proof, uuid};
use crate::api::{ApiError, Config};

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

pub(crate) async fn review(cfg: &Config, args: &[String]) -> anyhow::Result<()> {
    let a = anchor(cfg).await.map_err(cli_error)?;
    if matches!(args,[cmd] if cmd=="list") {
        let rows: Vec<Value> = sqlx::query_scalar(
            "SELECT jsonb_build_object('id',id,'address',address,'wallet',wallet,
            'authority',authority,'submittedAt',created_at) FROM token_profile_submissions
            WHERE chain_id=$1 AND genesis_hash=$2 AND status='pending' ORDER BY created_at",
        )
        .bind(cfg.chain_id)
        .bind(&a.genesis)
        .fetch_all(&cfg.db)
        .await?;
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }
    let usage = "Use profile-review list | show ID [WEBP_PATH] | approve ID | reject ID";
    ensure!(
        matches!(args, [cmd,_] if matches!(cmd.as_str(),"approve"|"reject"|"show"))
            || matches!(args,[cmd,_,_] if cmd=="show"),
        usage
    );
    let cmd = &args[0];
    let id = uuid(&args[1]).map_err(cli_error)?;
    if cmd == "show" {
        let (row,logo): (Value,Option<Vec<u8>>)=sqlx::query_as("SELECT jsonb_build_object('id',id,'status',status,'address',address,
              'wallet',wallet,'authority',authority,'website',website,'description',description,'submittedAt',created_at,
              'proofBlockHash',proof_block_hash,'hasSubmittedLogo',logo_webp IS NOT NULL),logo_webp
              FROM token_profile_submissions WHERE id=$1::text::uuid AND chain_id=$2 AND genesis_hash=$3")
            .bind(id).bind(cfg.chain_id).bind(&a.genesis).fetch_optional(&cfg.db).await?.context("Unknown submission")?;
        println!("{}", serde_json::to_string_pretty(&row)?);
        if let Some(path) = args.get(2) {
            use std::io::Write;
            let bytes = logo.context("There is no submitted logo")?;
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?
                .write_all(&bytes)?;
        }
        return Ok(());
    }
    if cmd == "reject" {
        let updated = sqlx::query(
            "UPDATE token_profile_submissions SET status='rejected',reviewed_at=clock_timestamp()
              WHERE id=$1::text::uuid AND chain_id=$2 AND genesis_hash=$3 AND status='pending'",
        )
        .bind(id)
        .bind(cfg.chain_id)
        .bind(&a.genesis)
        .execute(&cfg.db)
        .await?;
        ensure!(
            updated.rows_affected() == 1,
            "Unknown or already reviewed submission"
        );
    } else {
        let applicant: Applicant=sqlx::query_as("SELECT address,wallet,creation_tx_hash,message,signature
            FROM token_profile_submissions WHERE id=$1::text::uuid AND chain_id=$2 AND genesis_hash=$3 AND status='pending'")
            .bind(id).bind(cfg.chain_id).bind(&a.genesis).fetch_optional(&cfg.db).await?.context("Unknown or already reviewed submission")?;
        let (role, proof_hash) = proof::authorize(
            cfg,
            &a,
            &applicant.address,
            &applicant.wallet,
            applicant.creation_tx_hash.as_deref(),
            &applicant.message,
            &applicant.signature,
        )
        .await
        .map_err(cli_error)?;
        let mut db = cfg.db.begin().await?;
        let canonical: Option<String> =
            sqlx::query_scalar("SELECT hash FROM blocks WHERE hash=$1 FOR SHARE")
                .bind(&a.hash)
                .fetch_optional(&mut *db)
                .await?;
        ensure!(
            canonical.is_some(),
            "The verification block changed; retry approval"
        );
        let changed=sqlx::query("UPDATE token_profile_submissions s SET status='approved',reviewed_at=clock_timestamp(),
            authority=$2,approval_block_hash=$3,logo_submission_id=CASE WHEN s.logo_webp IS NOT NULL THEN s.id ELSE
              (SELECT p.logo_submission_id FROM approved_token_profiles p WHERE p.address=s.address) END
            WHERE s.id=$1::text::uuid AND s.status='pending'")
            .bind(id).bind(role).bind(proof_hash).execute(&mut *db).await?;
        ensure!(
            changed.rows_affected() == 1,
            "Submission was already reviewed"
        );
        db.commit().await?;
    }
    println!(
        "Submission {id} {}",
        if cmd == "approve" {
            "approved"
        } else {
            "rejected"
        }
    );
    Ok(())
}
