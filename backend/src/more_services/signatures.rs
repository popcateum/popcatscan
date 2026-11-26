use crate::api::{ApiError, Config, Pagination, Result, normalize_hex, snapshot};
use alloy_primitives::{Signature, keccak256};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Search {
    q: Option<String>,
}
async fn network(cfg: &Config) -> Result<String> {
    // Key publications by chain identity, including resets reusing a chain ID.
    sqlx::query_scalar("SELECT value FROM explorer_meta WHERE key='genesis_hash' AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)")
      .bind(cfg.chain_id.to_string()).fetch_optional(&cfg.db).await?.ok_or(ApiError::RpcUnavailable)
}
pub(super) async fn list(
    State(cfg): State<Config>,
    Query(search): Query<Search>,
    Query(page): Query<Pagination>,
) -> Result<Json<Value>> {
    let w = page.window()?;
    let raw = search.q.unwrap_or_default();
    let key = raw.trim().trim_start_matches('#');
    let (mut id, mut address) = (None, None);
    if !key.is_empty() {
        if let Ok(num) = key.parse::<i64>() {
            id = Some(num);
        } else {
            address = Some(normalize_hex(key, 40)?);
        }
    }
    let genesis: Option<String> =
        sqlx::query_scalar("SELECT value FROM explorer_meta WHERE key='genesis_hash'")
            .fetch_optional(&cfg.db)
            .await?;
    let mut db = snapshot(&cfg.db).await?;
    let cond = "FROM public_message_signatures WHERE chain_id=$1 AND genesis=$2 AND ($3::bigint IS NULL OR id=$3) AND ($4::text IS NULL OR signer=$4)";
    let total: i64 = sqlx::query_scalar(&format!("SELECT count(*) {cond}"))
        .bind(cfg.chain_id)
        .bind(&genesis)
        .bind(id)
        .bind(&address)
        .fetch_one(&mut *db)
        .await?;
    let items:Vec<Value>=sqlx::query_scalar(&format!("SELECT jsonb_build_object('id',id,'signer',signer,'message',message,'signature',signature,'timestamp',floor(extract(epoch FROM published_at))::bigint) {cond} ORDER BY id DESC LIMIT $5 OFFSET $6"))
        .bind(cfg.chain_id).bind(&genesis).bind(id).bind(address).bind(w.size).bind(w.offset).fetch_all(&mut *db).await?;
    Ok(Json(
        json!({"items":items,"total":total,"page":w.page,"pageSize":w.size}),
    ))
}
#[derive(Deserialize)]
pub(super) struct Publication {
    address: String,
    message: String,
    signature: String,
}
pub(super) async fn publish(
    State(cfg): State<Config>,
    Json(s): Json<Publication>,
) -> Result<Json<Value>> {
    let signer = normalize_hex(&s.address, 40)?;
    if s.message.trim().is_empty()
        || s.message.len() > 4096
        || s.message
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
    {
        return Err(ApiError::BadRequest(
            "Enter a text message of up to 4096 UTF-8 bytes.",
        ));
    }
    let signature = normalize_hex(&s.signature, 130)?;
    let sig = signature
        .parse::<Signature>()
        .map_err(|_| ApiError::BadRequest("Invalid personal-sign signature."))?;
    let recovered = sig
        .recover_address_from_msg(s.message.as_bytes())
        .map_err(|_| ApiError::BadRequest("Invalid signature."))?;
    if format!("{recovered:#x}") != signer {
        return Err(ApiError::BadRequest(
            "The signature does not match this address and message.",
        ));
    }
    let genesis = network(&cfg).await?;
    let digest = keccak256(s.message.as_bytes()).to_string();
    let id:i64=sqlx::query_scalar("INSERT INTO public_message_signatures(chain_id,genesis,signer,message,digest,signature) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(chain_id,genesis,signer,digest) DO UPDATE SET signer=excluded.signer RETURNING id")
      .bind(cfg.chain_id).bind(genesis).bind(signer).bind(s.message).bind(digest).bind(signature).fetch_one(&cfg.db).await?;
    Ok(Json(json!({"id":id})))
}
