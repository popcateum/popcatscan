use std::time::Duration;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use reqwest::Url;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use tokio::sync::Semaphore;

use crate::api::{ApiError, Config, Result, normalize_hex};

mod input;
mod logo;
pub(crate) use logo::{prepare as prepare_logo, static_webp as sanitize_admin_logo};
mod proof;
pub(crate) use proof::signed as verify_wallet_signature;
mod review;
use input::{Draft, Profile};
pub(crate) use review::{operation as review_operation, review};

pub(crate) async fn backfill_logos(cfg: &Config) -> anyhow::Result<()> {
    logo::backfill(&cfg.db).await
}

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/token/{address}/profile", get(public_profile))
        .route("/api/token/{address}/logo", get(logo))
        .route("/api/token/{address}/profile/challenge", post(challenge))
        .route("/api/token/{address}/profile/submissions", post(submit))
        .route("/api/token/{address}/profile/submissions/{id}", get(status))
        .layer(DefaultBodyLimit::max(220 * 1024))
}

#[derive(FromRow)]
struct Anchor {
    height: i64,
    hash: String,
    genesis: String,
}

async fn anchor(cfg: &Config) -> Result<Anchor> {
    sqlx::query_as(
        "SELECT number AS height,hash,g.value AS genesis FROM blocks
         CROSS JOIN explorer_meta g WHERE g.key='genesis_hash'
         AND EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
         AND EXISTS (SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)
         ORDER BY number DESC LIMIT 1",
    )
    .bind(cfg.chain_id.to_string())
    .fetch_optional(&cfg.db)
    .await?
    .ok_or(ApiError::BadRequest(
        "Profile submissions require an indexed live network.",
    ))
}

pub(crate) fn origin() -> Result<String> {
    let url = std::env::var("PROFILE_ORIGIN")
        .ok()
        .and_then(|s| Url::parse(&s).ok())
        .filter(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.host().is_some()
                && u.path() == "/"
                && u.query().is_none()
                && u.fragment().is_none()
                && u.username().is_empty()
                && u.password().is_none()
        })
        .ok_or(ApiError::BadRequest(
            "The operator must configure PROFILE_ORIGIN to accept submissions.",
        ))?;
    Ok(url.origin().ascii_serialization())
}

#[derive(FromRow)]
struct Challenge {
    nonce: String,
    expires: i64,
}

fn message(
    c: &Challenge,
    origin: &str,
    chain_id: i64,
    genesis: &str,
    address: &str,
    p: &Profile,
) -> String {
    format!(
        "PopcatScan token profile update\nSite: {origin}\nChain ID: {chain_id}\nGenesis: {genesis}\nContract: {address}\nWallet: {}\nProfile content hash: {}\nNonce: {}\nExpires at (Unix seconds): {}\nSigning requests review of this profile update.",
        p.wallet,
        p.digest(),
        c.nonce,
        c.expires
    )
}

pub(crate) fn uuid(raw: &str) -> Result<&str> {
    if raw.len() == 36
        && raw.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        Ok(raw)
    } else {
        Err(ApiError::BadRequest("Invalid receipt or challenge ID."))
    }
}

static PROOFS: Semaphore = Semaphore::const_new(4);

async fn require_token(cfg: &Config, address: &str) -> Result<()> {
    let indexed: bool = sqlx::query_scalar("SELECT EXISTS(SELECT FROM tokens WHERE address=$1)")
        .bind(address)
        .fetch_one(&cfg.db)
        .await?;
    if !indexed {
        cfg.inspector
            .as_ref()
            .ok_or(ApiError::RpcUnavailable)?
            .inspect(cfg.chain_id, address)
            .await?;
    }
    Ok(())
}

async fn intake_policy(tx: &mut sqlx::PgConnection, has_logo: bool) -> Result<()> {
    let (profiles, logos): (bool, bool) = sqlx::query_as(
        "SELECT profiles_enabled,logos_enabled FROM admin_policy WHERE id=1 FOR SHARE",
    )
    .fetch_one(tx)
    .await?;
    if !profiles || (has_logo && !logos) {
        return Err(ApiError::BadRequest(
            "The operator has paused this type of project update.",
        ));
    }
    Ok(())
}

async fn challenge(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Json(draft): Json<Draft>,
) -> Result<Json<Value>> {
    let origin = origin()?;
    let address = normalize_hex(&raw, 40)?;
    let a = anchor(&cfg).await?;
    require_token(&cfg, &address).await?;
    let p = draft.validate().await?;
    let mut db = cfg.db.begin().await?;
    intake_policy(&mut db, p.logo.is_some()).await?;
    // Serialize challenge admission so bursts cannot grow this short-lived table without bound.
    sqlx::query("SELECT pg_advisory_xact_lock(5980462001)")
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM token_profile_challenges WHERE expires_at<=clock_timestamp()")
        .execute(&mut *db)
        .await?;
    let challenge: Challenge=sqlx::query_as(
        "INSERT INTO token_profile_challenges(address,wallet,chain_id,genesis_hash,origin,payload_hash)
         SELECT $1,$2,$3,$4,$5,$6 WHERE (SELECT count(*) FROM token_profile_challenges)<8192
         RETURNING nonce::text AS nonce,floor(extract(epoch FROM expires_at))::bigint AS expires")
        .bind(&address).bind(&p.wallet).bind(cfg.chain_id).bind(&a.genesis).bind(&origin).bind(p.digest())
        .fetch_optional(&mut *db).await?.ok_or(ApiError::BadRequest("The challenge queue is busy. Try again later."))?;
    db.commit().await?;
    Ok(Json(
        json!({"nonce":challenge.nonce,"expiresAt":challenge.expires,"message":message(&challenge,&origin,cfg.chain_id,&a.genesis,&address,&p)}),
    ))
}

#[derive(Deserialize)]
struct Submission {
    #[serde(flatten)]
    draft: Draft,
    nonce: String,
    signature: String,
}

async fn submit(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
    Json(s): Json<Submission>,
) -> Result<(StatusCode, Json<Value>)> {
    let _slot = PROOFS
        .try_acquire()
        .map_err(|_| ApiError::BadRequest("Wallet verification is busy. Try again shortly."))?;
    let nonce = uuid(&s.nonce)?;
    let origin = origin()?;
    let address = normalize_hex(&raw, 40)?;
    let a = anchor(&cfg).await?;
    let p = s.draft.validate().await?;
    let invalid = || {
        ApiError::BadRequest("Challenge expired, was already used, or does not match this profile.")
    };
    let c: Challenge=sqlx::query_as(
        "SELECT nonce::text AS nonce,floor(extract(epoch FROM expires_at))::bigint AS expires
         FROM token_profile_challenges WHERE nonce=$1::text::uuid AND expires_at>clock_timestamp()
         AND address=$2 AND wallet=$3 AND chain_id=$4 AND genesis_hash=$5 AND origin=$6 AND payload_hash=$7")
        .bind(nonce).bind(&address).bind(&p.wallet).bind(cfg.chain_id).bind(&a.genesis)
        .bind(&origin).bind(p.digest()).fetch_optional(&cfg.db).await?.ok_or_else(invalid)?;
    let msg = message(&c, &origin, cfg.chain_id, &a.genesis, &address, &p);
    require_token(&cfg, &address).await?;
    let (role, proof_hash) = tokio::time::timeout(
        Duration::from_secs(15),
        proof::authorize(
            &cfg,
            &a,
            &address,
            &p.wallet,
            p.creation_tx_hash.as_deref(),
            &msg,
            &s.signature,
        ),
    )
    .await
    .map_err(|_| ApiError::RpcUnavailable)??;
    let mut db = cfg.db.begin().await?;
    intake_policy(&mut db, p.logo.is_some()).await?;
    let taken=sqlx::query("DELETE FROM token_profile_challenges WHERE nonce=$1::text::uuid AND expires_at>clock_timestamp()")
        .bind(nonce).execute(&mut *db).await?;
    if taken.rows_affected() != 1 {
        return Err(invalid());
    }
    let canonical: bool = sqlx::query_scalar("SELECT public.lock_canonical_block($1)")
        .bind(&a.hash)
        .fetch_one(&mut *db)
        .await?;
    if !canonical {
        return Err(ApiError::BadRequest(
            "The verification block changed. Try again.",
        ));
    }
    let added=sqlx::query(
        "INSERT INTO token_profile_submissions(id,address,wallet,chain_id,genesis_hash,creation_tx_hash,message,
         signature,authority,proof_block_hash,website,description,logo_webp,signed_logo_hash)
         VALUES($1::text::uuid,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14) ON CONFLICT DO NOTHING")
        .bind(nonce).bind(&address).bind(&p.wallet).bind(cfg.chain_id).bind(&a.genesis).bind(&p.creation_tx_hash)
        .bind(msg).bind(s.signature).bind(role).bind(proof_hash).bind(p.website).bind(p.description)
        .bind(p.logo.as_ref().map(|l| &l.webp)).bind(p.logo.as_ref().map(|l| l.signed_hash.to_string())).execute(&mut *db).await?;
    if added.rows_affected() != 1 {
        return Err(ApiError::BadRequest(
            "This token already has a submission awaiting review.",
        ));
    }
    db.commit().await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({"id":c.nonce,"status":"pending"})),
    ))
}

async fn public_profile(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
) -> Result<Json<Option<Value>>> {
    let address = normalize_hex(&raw, 40)?;
    let profile=sqlx::query_scalar("SELECT jsonb_build_object('address',address,'website',website,
        'description',description,'logoUrl',CASE WHEN has_logo THEN '/api/token/'||address||'/logo' END)
        FROM visible_token_profiles WHERE address=$1").bind(address).fetch_optional(&cfg.db).await?;
    Ok(Json(profile))
}

async fn logo(State(cfg): State<Config>, Path(raw): Path<String>) -> Result<Response> {
    let address = normalize_hex(&raw, 40)?;
    let bytes: Vec<u8> = sqlx::query_scalar(
        "SELECT coalesce(l.image,s.logo_webp) FROM visible_token_profiles p
         LEFT JOIN admin_token_logos l ON l.address=p.address AND p.has_admin_logo
         LEFT JOIN token_profile_submissions s ON s.id=p.logo_submission_id
         WHERE p.address=$1 AND p.has_logo AND (l.image IS NOT NULL OR s.logo_webp IS NOT NULL)",
    )
    .bind(address)
    .fetch_optional(&cfg.db)
    .await?
    .ok_or(ApiError::Missing)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        bytes,
    )
        .into_response())
}

async fn status(
    State(cfg): State<Config>,
    Path((raw, id)): Path<(String, String)>,
) -> Result<Json<Value>> {
    let address = normalize_hex(&raw, 40)?;
    let status=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'status',status,'reason',decision_reason,
        'createdAt',floor(extract(epoch FROM created_at))::bigint,'reviewedAt',floor(extract(epoch FROM reviewed_at))::bigint)
        FROM token_profile_submissions WHERE id=$1::text::uuid AND address=$2 AND chain_id=$3
        AND genesis_hash=(SELECT value FROM explorer_meta WHERE key='genesis_hash')")
        .bind(uuid(&id)?).bind(address).bind(cfg.chain_id).fetch_optional(&cfg.db).await?.ok_or(ApiError::Missing)?;
    Ok(Json(status))
}
