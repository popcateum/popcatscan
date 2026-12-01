use std::time::Duration;

use alloy_primitives::U256;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
    routing::{get, post},
};
use serde_json::Value;
use tokio::sync::Semaphore;

use crate::api::{ApiError, Config, Result, normalize_hex};

mod media;

static READERS: Semaphore = Semaphore::const_new(4);

pub(crate) fn router() -> Router<Config> {
    Router::new()
        .route("/api/nft/{address}/{id}", get(get_item))
        .route("/api/nft/{address}/{id}/metadata", post(refresh))
        .route("/api/nft/{address}/{id}/image", get(image))
}

fn key((address, id): (String, String)) -> Result<(String, U256)> {
    let address = normalize_hex(&address, 40)?;
    if id.is_empty() || id.len() > 78 || !id.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::BadRequest("Invalid NFT token ID"));
    }
    let id =
        U256::from_str_radix(&id, 10).map_err(|_| ApiError::BadRequest("Invalid NFT token ID"))?;
    Ok((address, id))
}

async fn item(cfg: &Config, address: &str, id: U256) -> Result<Json<Value>> {
    let record: Option<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object(
           'address', t.address,'id',$2::text,'standard',t.standard,'collection',coalesce(t.name,t.symbol),
           'lastTransfer',last.tx_hash,'lastBlock',last.block_number,'recipient',last.to_address,
           'live', EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') AND
                   EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$3),
           'metadata',m.metadata,'uri',m.token_uri,'hasImage',m.thumbnail IS NOT NULL AND NOT EXISTS(SELECT FROM report_overlays o WHERE o.kind='nft' AND o.address=t.address AND o.token_id=$2::text AND o.action='hide_image'),
           'updatedAt',extract(epoch FROM m.updated_at)::bigint,'checkedAt',extract(epoch FROM m.checked_at)::bigint,
           'refreshing',coalesce(m.checking_since > now()-interval '60 seconds',false),'error',m.error)
         FROM tokens t
         CROSS JOIN LATERAL (SELECT tx_hash,block_number,to_address FROM token_transfers
             WHERE contract_address=t.address AND token_id=$2::text::numeric ORDER BY block_number DESC,log_index DESC,batch_index DESC LIMIT 1) last
         LEFT JOIN nft_item_metadata m ON m.contract_address=t.address AND m.token_id=$2::text::numeric
         WHERE t.address=$1 AND t.standard IN ('ERC-721','ERC-1155')"
    ).bind(address).bind(id.to_string()).bind(cfg.chain_id.to_string()).fetch_optional(&cfg.db).await?;
    record.map(Json).ok_or(ApiError::Missing)
}

async fn get_item(
    State(cfg): State<Config>,
    Path(raw): Path<(String, String)>,
) -> Result<Json<Value>> {
    let (address, id) = key(raw)?;
    item(&cfg, &address, id).await
}

async fn refresh(
    State(cfg): State<Config>,
    Path(raw): Path<(String, String)>,
) -> Result<Json<Value>> {
    let (address, id) = key(raw)?;
    let current = item(&cfg, &address, id).await?;
    let standard = current["standard"].as_str().ok_or(ApiError::Missing)?;
    if current["live"] != true {
        return Err(ApiError::BadRequest(
            "Metadata refresh requires a live chain",
        ));
    }
    let inspector = cfg.inspector.as_ref().ok_or(ApiError::RpcUnavailable)?;
    let _permit = READERS
        .try_acquire()
        .map_err(|_| ApiError::RpcUnavailable)?;

    // Reserve once across tabs and API instances. An interrupted request becomes retryable.
    let claim: Option<String> = sqlx::query_scalar(
        "INSERT INTO nft_item_metadata(contract_address,token_id,checking_since) VALUES ($1,$2::text::numeric,now())
         ON CONFLICT(contract_address,token_id) DO UPDATE SET checking_since=now()
           WHERE coalesce(nft_item_metadata.checking_since,'-infinity') < now()-interval '60 seconds'
             AND coalesce(nft_item_metadata.checked_at,'-infinity') < now()-interval '15 seconds'
         RETURNING checking_since::text"
    ).bind(&address).bind(id.to_string()).fetch_optional(&cfg.db).await?;
    let Some(claim) = claim else {
        let mut latest = item(&cfg, &address, id).await?;
        latest["refreshLimited"] = Value::Bool(true);
        return Ok(latest);
    };
    let anchor: String = sqlx::query_scalar("SELECT hash FROM blocks ORDER BY number DESC LIMIT 1")
        .fetch_one(&cfg.db)
        .await?;
    let mut uri = None;
    let mut parsed = None;
    let mut thumb = None;
    let read = async {
        let raw = inspector
            .nft_token_uri(cfg.chain_id, &address, id, standard, &anchor)
            .await
            .map_err(|_| "The node could not read the token URI at the indexed block.")?
            .ok_or("The contract did not return a token URI.")?;
        uri = Some(raw);
        let raw = uri.as_deref().unwrap();
        let substitution = (standard == "ERC-1155").then(|| format!("{id:064x}"));
        let (meta, artwork) = media::metadata(raw, substitution.as_deref()).await?;
        parsed = Some(meta);
        if let Some(artwork) = artwork {
            thumb = Some(media::thumbnail(&artwork).await?);
        }
        Ok::<(), &str>(())
    };
    let failure = tokio::time::timeout(Duration::from_secs(48), read)
        .await
        .unwrap_or(Err("Metadata refresh timed out."))
        .err();
    // Keep the previous complete preview together if a new URI or its artwork is unavailable.
    sqlx::query(
        "UPDATE nft_item_metadata m SET checking_since=NULL,checked_at=clock_timestamp(),error=$4,
          updated_at=CASE WHEN $5::jsonb IS NOT NULL AND (metadata IS NULL OR $4 IS NULL) THEN clock_timestamp() ELSE updated_at END,
          token_uri=CASE WHEN metadata IS NULL OR $4 IS NULL THEN coalesce($6,token_uri) ELSE token_uri END,
          source_block_hash=CASE WHEN metadata IS NULL OR $4 IS NULL THEN $8 ELSE source_block_hash END,
          metadata=CASE WHEN metadata IS NULL OR $4 IS NULL THEN coalesce($5,metadata) ELSE metadata END,
          thumbnail=CASE WHEN metadata IS NULL OR $4 IS NULL THEN $7 ELSE thumbnail END
         WHERE contract_address=$1 AND token_id=$2::text::numeric AND checking_since=$3::text::timestamptz
           AND EXISTS(SELECT FROM blocks WHERE hash=$8)"
    ).bind(&address).bind(id.to_string()).bind(claim).bind(failure).bind(parsed).bind(uri)
        .bind(thumb).bind(anchor).execute(&cfg.db).await?;
    item(&cfg, &address, id).await
}

async fn image(
    State(cfg): State<Config>,
    Path(raw): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let (address, id) = key(raw)?;
    let data: Option<Vec<u8>>=sqlx::query_scalar(
        "SELECT thumbnail FROM nft_item_metadata WHERE contract_address=$1 AND token_id=$2::text::numeric AND thumbnail IS NOT NULL AND NOT EXISTS(SELECT FROM report_overlays o WHERE o.kind='nft' AND o.address=$1 AND o.token_id=$2::text AND o.action='hide_image')"
    ).bind(address).bind(id.to_string()).fetch_optional(&cfg.db).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        data.ok_or(ApiError::Missing)?,
    ))
}
