use crate::api::{ApiError, Config, Result, normalize_hex};
use alloy_primitives::{U256, keccak256};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query, State},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

mod intake;
mod moderation;
pub use moderation::operation;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/reports/challenge", post(intake::challenge))
        .route("/api/reports/submit", post(intake::submit))
        .route("/api/reports/mine", post(intake::mine))
        .route("/api/reports/notice", get(notices))
        .layer(DefaultBodyLimit::max(640 * 1024))
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    kind: String,
    address: String,
    #[serde(default)]
    token_id: String,
}
impl Target {
    fn clean(mut self) -> Result<Self> {
        self.address = normalize_hex(&self.address, 40)?;
        match self.kind.as_str() {
            "nft" => {
                if self.token_id.is_empty()
                    || self.token_id.len() > 78
                    || !self.token_id.bytes().all(|b| b.is_ascii_digit())
                {
                    return Err(ApiError::BadRequest("Invalid NFT token ID."));
                }
                self.token_id = U256::from_str_radix(&self.token_id, 10)
                    .map_err(|_| ApiError::BadRequest("Invalid NFT token ID."))?
                    .to_string();
            }
            "token" | "collection" | "contract" if self.token_id.is_empty() => (),
            _ => return Err(ApiError::BadRequest("Invalid report target.")),
        }
        Ok(self)
    }
}
async fn network(cfg: &Config) -> Result<(String, String)> {
    sqlx::query_as("SELECT g.value,b.hash FROM explorer_meta g CROSS JOIN LATERAL (SELECT hash FROM blocks ORDER BY number DESC LIMIT 1) b
    WHERE g.key='genesis_hash' AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)")
        .bind(cfg.chain_id.to_string()).fetch_optional(&cfg.db).await?.ok_or(ApiError::BadRequest("Reports require an indexed live network."))
}

struct Snapshot {
    info: Value,
    image: Option<Vec<u8>>,
    mime: Option<&'static str>,
}
async fn snapshot(cfg: &Config, t: &Target, hash: &str) -> Result<Snapshot> {
    let mut db = cfg.db.acquire().await?;
    snapshot_on(cfg, t, hash, &mut db).await
}
async fn snapshot_on(
    cfg: &Config,
    t: &Target,
    hash: &str,
    db: &mut PgConnection,
) -> Result<Snapshot> {
    type Source = (Value, Option<Vec<u8>>);
    let (mut info,image):Source=match t.kind.as_str() {
        "nft" => sqlx::query_as("SELECT jsonb_build_object('name',coalesce(m.metadata->>'name',t.name),'description',m.metadata->>'description','version',m.source_block_hash,'attributes',m.metadata->'attributes','collection',t.name,'uri',left(m.token_uri,1000)),m.thumbnail FROM tokens t
            LEFT JOIN nft_item_metadata m ON m.contract_address=t.address AND m.token_id=$2::text::numeric
            WHERE t.address=$1 AND t.standard IN ('ERC-721','ERC-1155') AND EXISTS(SELECT FROM token_transfers WHERE contract_address=t.address AND token_id=$2::text::numeric)").bind(&t.address).bind(&t.token_id).fetch_optional(&mut *db).await?.ok_or(ApiError::Missing)?,
        "contract" => {
            let known:Option<String>=sqlx::query_scalar("SELECT coalesce((SELECT name FROM live_verified_contracts v JOIN blocks b ON (b.number,b.hash)=(v.block_number,v.block_hash) WHERE v.address=$1),(SELECT coalesce(name,symbol,address) FROM tokens WHERE address=$1),(SELECT address FROM more_contract_creations WHERE address=$1 ORDER BY block_number DESC LIMIT 1))").bind(&t.address).fetch_one(&mut *db).await?;
            if known.is_none() {
                let node=cfg.inspector.as_ref().ok_or(ApiError::RpcUnavailable)?;
                match node.wallet_state(cfg.chain_id,&t.address,hash).await.account_type {
                    Some("contract") => (), Some(_) => return Err(ApiError::Missing), None => return Err(ApiError::RpcUnavailable),
                }
            }
            (json!({"name":known.as_deref().unwrap_or(&t.address)}), None)
        }
        _ => {
            let known:Option<Source>=sqlx::query_as("SELECT jsonb_build_object('name',coalesce(t.name,t.symbol,t.address),'website',p.website,'description',p.description,'version',p.submission_id,'standard',t.standard),coalesce(l.image,s.logo_webp)
            FROM tokens t LEFT JOIN token_profile_display_source p ON p.address=t.address
            LEFT JOIN admin_token_logos l ON l.address=p.address AND p.has_admin_logo
            LEFT JOIN token_profile_submissions s ON s.id=p.logo_submission_id WHERE t.address=$1 AND (t.standard='ERC-20')=$2")
                .bind(&t.address).bind(t.kind=="token").fetch_optional(&mut *db).await?;
            match known {
                Some(data)=>data,
                None=>{
                    let node=cfg.inspector.as_ref().ok_or(ApiError::RpcUnavailable)?;
                    let meta=node.inspect(cfg.chain_id,&t.address).await?;
                    if (meta.standard=="ERC-20")!=(t.kind=="token") {return Err(ApiError::Missing);}
                    (json!({"name":meta.name,"standard":meta.standard}),None)
                }
            }
        }
    };
    info["imageHash"] = json!(image.as_ref().map(keccak256).map(|s| s.to_string()));
    info["fingerprint"] = json!(keccak256(info.to_string()).to_string());
    info["block"] = json!(hash);
    Ok(Snapshot {
        info,
        image,
        mime: match t.kind.as_str() {
            "nft" => Some("image/png"),
            "token" | "collection" => Some("image/webp"),
            _ => None,
        },
    })
}

async fn notices(State(cfg): State<Config>, Query(t): Query<Target>) -> Result<Json<Value>> {
    let t = t.clean()?;
    let actions:Vec<String>=sqlx::query_scalar("SELECT DISTINCT action FROM report_overlays WHERE kind=$1 AND address=$2 AND token_id=$3 ORDER BY action")
        .bind(t.kind).bind(t.address).bind(t.token_id).fetch_all(&cfg.db).await?;
    Ok(Json(json!({"actions":actions})))
}

pub fn start(cfg: &Config) {
    let db = cfg.db.clone();
    tokio::spawn(async move {
        loop {
            let result = async {
                let mut tx = db.begin().await?;
                sqlx::query("UPDATE report_entries e SET email=NULL,screenshot=NULL,evidence_url=NULL,description='[Evidence retention period elapsed]',tx_hash=NULL,block_number=NULL
                FROM report_cases c,admin_policy p WHERE c.id=e.case_id AND p.id=1 AND c.status IN ('resolved','dismissed') AND c.updated_at < now()-p.retention_days*interval '1 day' AND e.description<>'[Evidence retention period elapsed]'").execute(&mut *tx).await?;
                sqlx::query("UPDATE report_cases c SET snapshot_image=NULL,snapshot=jsonb_build_object('fingerprint',snapshot->'fingerprint','expired',true) FROM admin_policy p WHERE p.id=1 AND c.status IN ('resolved','dismissed') AND c.updated_at<now()-p.retention_days*interval '1 day' AND NOT(snapshot?'expired')").execute(&mut *tx).await?;
                tx.commit().await
            };
            if let Err(e) = result.await {
                tracing::warn!(error=%e,"report retention job failed");
            }
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        }
    });
}
