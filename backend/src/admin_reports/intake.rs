use super::*;
use alloy_primitives::Signature;
use reqwest::Url;
use std::io::Cursor;
use tokio::sync::Semaphore;

const CATEGORIES: &[&str] = &[
    "impersonation",
    "phishing",
    "misleading",
    "abuse",
    "copyright",
    "privacy",
    "suspicious_activity",
    "other",
];
static VERIFIERS: Semaphore = Semaphore::const_new(6);

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Draft {
    target: Target,
    category: String,
    description: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    evidence_url: String,
    #[serde(default)]
    tx_hash: String,
    #[serde(default)]
    block_number: Option<i64>,
    #[serde(default)]
    screenshot: String,
    #[serde(default)]
    case_id: String,
}
impl Draft {
    fn clean(mut self) -> Result<Self> {
        self.target = self.target.clean()?;
        self.description = self.description.trim().to_owned();
        self.email = self.email.trim().to_owned();
        self.evidence_url = self.evidence_url.trim().to_owned();
        if !CATEGORIES.contains(&self.category.as_str())
            || !(5..=3000).contains(&self.description.chars().count())
        {
            return Err(ApiError::BadRequest(
                "Choose a reason and enter 5–3,000 characters of detail.",
            ));
        }
        if !self.evidence_url.is_empty() {
            let url = Url::parse(&self.evidence_url)
                .map_err(|_| ApiError::BadRequest("Invalid evidence URL."))?;
            if self.evidence_url.len() > 2000
                || url.scheme() != "https"
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err(ApiError::BadRequest("Evidence links must be HTTPS URLs."));
            }
        }
        if !self.tx_hash.is_empty() {
            self.tx_hash = normalize_hex(&self.tx_hash, 64)?;
        }
        if self.block_number.is_some_and(|v| v < 0) {
            return Err(ApiError::BadRequest("Invalid block number."));
        }
        if !self.email.is_empty()
            && (self.email.len() > 254
                || self.email.chars().any(char::is_whitespace)
                || !self
                    .email
                    .split_once('@')
                    .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@')))
        {
            return Err(ApiError::BadRequest("Invalid contact email."));
        }
        if self.screenshot.len() > 560_000 {
            return Err(ApiError::BadRequest(
                "Screenshot exceeds the 400 KiB limit.",
            ));
        }
        if !self.case_id.is_empty() {
            crate::token_profile::uuid(&self.case_id)?;
        }
        Ok(self)
    }
    fn digest(&self) -> String {
        keccak256(serde_json::to_vec(self).expect("serializable report")).to_string()
    }
}
fn screenshot(raw: String) -> Result<Option<Vec<u8>>> {
    if raw.is_empty() {
        return Ok(None);
    }
    let bad = || {
        ApiError::BadRequest(
            "Upload a static WebP screenshot up to 1,280 pixels per side and 400 KiB.",
        )
    };
    let bytes = STANDARD.decode(raw).map_err(|_| bad())?;
    if bytes.len() > 400 * 1024
        || image::guess_format(&bytes).ok() != Some(image::ImageFormat::WebP)
    {
        return Err(bad());
    }
    let reader = || image::ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::WebP);
    let (w, h) = reader().into_dimensions().map_err(|_| bad())?;
    if w == 0 || h == 0 || w > 1280 || h > 1280 {
        return Err(bad());
    }
    let decoded = reader().decode().map_err(|_| bad())?;
    let mut out = Cursor::new(Vec::new());
    decoded
        .write_to(&mut out, image::ImageFormat::WebP)
        .map_err(|_| bad())?;
    if out.position() > 3 * 1024 * 1024 {
        return Err(bad());
    }
    Ok(Some(out.into_inner()))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    wallet: String,
    purpose: String,
    draft: Option<Draft>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Signed {
    wallet: String,
    nonce: String,
    signature: String,
    draft: Option<Draft>,
}

async fn intake_open(db: &mut PgConnection, category: &str) -> Result<()> {
    let active: bool =
        sqlx::query_scalar("SELECT reports_enabled AND $1=ANY(report_categories) FROM admin_policy WHERE id=1 FOR SHARE").bind(category)
            .fetch_one(db)
            .await?;
    if !active {
        return Err(ApiError::BadRequest(
            "New reports are paused for this reason.",
        ));
    }
    Ok(())
}

pub(super) async fn challenge(
    State(cfg): State<Config>,
    Json(r): Json<Request>,
) -> Result<Json<Value>> {
    let wallet = normalize_hex(&r.wallet, 40)?;
    let (genesis, _) = network(&cfg).await?;
    let origin = crate::token_profile::origin()?;
    let (digest, caption, intake_category) = match (r.purpose.as_str(), r.draft) {
        ("submit", Some(draft)) => {
            let draft = draft.clean()?;
            (
                draft.digest(),
                format!(
                    "Report {} {} {}\nReason: {}",
                    draft.target.kind, draft.target.address, draft.target.token_id, draft.category
                ),
                draft.case_id.is_empty().then_some(draft.category),
            )
        }
        ("mine", None) => (
            "mine".to_owned(),
            "View my private report history".to_owned(),
            None,
        ),
        _ => return Err(ApiError::BadRequest("Invalid report signing request.")),
    };
    let mut tx = cfg.db.begin().await?;
    if let Some(category) = intake_category {
        intake_open(&mut tx, &category).await?;
    }
    sqlx::query("SELECT pg_advisory_xact_lock(177284901)")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM report_challenges WHERE expires_at<=now()")
        .execute(&mut *tx)
        .await?;
    let full: bool = sqlx::query_scalar("SELECT count(*)>=8192 FROM report_challenges")
        .fetch_one(&mut *tx)
        .await?;
    if full {
        return Err(ApiError::BadRequest(
            "Signing queue is busy. Try again later.",
        ));
    }
    let (id,expires):(String,i64)=sqlx::query_as("SELECT gen_random_uuid()::text,floor(extract(epoch from now()+interval '10 minutes'))::bigint").fetch_one(&mut *tx).await?;
    let message = format!(
        "PopcatScan community reports\nSite: {origin}\nChain ID: {}\nGenesis: {genesis}\nWallet: {wallet}\n{caption}\nData digest: {digest}\nNonce: {id}\nExpires at (Unix seconds): {expires}\nThis signature does not send a transaction.",
        cfg.chain_id
    );
    sqlx::query("INSERT INTO report_challenges(id,chain_id,genesis,wallet,purpose,digest,message,expires_at) VALUES($1::text::uuid,$2,$3,$4,$5,$6,$7,to_timestamp($8::double precision))")
        .bind(&id).bind(cfg.chain_id).bind(genesis).bind(wallet).bind(r.purpose).bind(digest).bind(&message).bind(expires as f64).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(
        json!({"nonce":id,"message":message,"expiresAt":expires}),
    ))
}

struct WalletProof {
    wallet: String,
    genesis: String,
    block: String,
    method: &'static str,
    message_hash: String,
}
async fn signature(cfg: &Config, r: &Signed, purpose: &str, digest: &str) -> Result<WalletProof> {
    crate::token_profile::uuid(&r.nonce)?;
    let wallet = normalize_hex(&r.wallet, 40)?;
    let (genesis, block) = network(cfg).await?;
    let message: String=sqlx::query_scalar("SELECT message FROM report_challenges WHERE id=$1::text::uuid AND wallet=$2 AND purpose=$3 AND digest=$4 AND chain_id=$5 AND genesis=$6 AND expires_at>now()")
        .bind(&r.nonce).bind(&wallet).bind(purpose).bind(digest).bind(cfg.chain_id).bind(&genesis).fetch_optional(&cfg.db).await?.ok_or(ApiError::BadRequest("Signing request expired, was used, or does not match the submitted data."))?;
    let signed = r
        .signature
        .parse::<Signature>()
        .ok()
        .and_then(|s| s.recover_address_from_msg(message.as_bytes()).ok())
        .is_some_and(|addr| format!("{addr:#x}") == wallet);
    if !signed {
        let node = cfg
            .inspector
            .as_ref()
            .ok_or(ApiError::BadRequest("Invalid wallet signature."))?;
        crate::token_profile::verify_wallet_signature(
            node,
            &wallet,
            &message,
            &r.signature,
            &block,
        )
        .await?;
    }
    Ok(WalletProof {
        wallet,
        genesis,
        block,
        method: if signed { "eip191" } else { "eip1271" },
        message_hash: alloy_primitives::eip191_hash_message(message.as_bytes()).to_string(),
    })
}
async fn consume(tx: &mut PgConnection, id: &str) -> Result<()> {
    if sqlx::query(
        "DELETE FROM report_challenges WHERE id=$1::text::uuid AND expires_at>clock_timestamp()",
    )
    .bind(id)
    .execute(tx)
    .await?
    .rows_affected()
        != 1
    {
        return Err(ApiError::BadRequest(
            "Signing request already used or expired.",
        ));
    }
    Ok(())
}
pub(super) async fn mine(State(cfg): State<Config>, Json(r): Json<Signed>) -> Result<Json<Value>> {
    let _slot = VERIFIERS
        .try_acquire()
        .map_err(|_| ApiError::BadRequest("Verification is busy. Try again."))?;
    let WalletProof {
        wallet, genesis, ..
    } = signature(&cfg, &r, "mine", "mine").await?;
    let mut tx = cfg.db.begin().await?;
    consume(&mut tx, &r.nonce).await?;
    let rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',c.id,'kind',c.kind,'address',c.address,'tokenId',c.token_id,'category',c.category,'status',c.status,'result',c.public_reason,'action',c.action,'updatedAt',c.updated_at)
    FROM report_cases c WHERE chain_id=$1 AND genesis=$2 AND EXISTS(SELECT FROM report_entries WHERE case_id=c.id AND wallet=$3) ORDER BY updated_at DESC")
        .bind(cfg.chain_id).bind(genesis).bind(wallet).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({"items":rows})))
}

pub(super) async fn submit(
    State(cfg): State<Config>,
    Json(mut r): Json<Signed>,
) -> Result<Json<Value>> {
    let _slot = VERIFIERS
        .try_acquire()
        .map_err(|_| ApiError::BadRequest("Verification is busy. Try again."))?;
    let d = r
        .draft
        .take()
        .ok_or(ApiError::BadRequest("A report is required."))?
        .clean()?;
    let digest = d.digest();
    let WalletProof {
        wallet,
        genesis,
        block,
        method,
        message_hash,
    } = signature(&cfg, &r, "submit", &digest).await?;
    let snap = snapshot(&cfg, &d.target, &block).await?;
    let t = &d.target;
    let image = tokio::task::spawn_blocking(move || screenshot(d.screenshot))
        .await
        .map_err(|_| ApiError::BadRequest("Screenshot could not be processed."))??;
    let mut tx = cfg.db.begin().await?;
    consume(&mut tx, &r.nonce).await?;
    if d.case_id.is_empty() {
        intake_open(&mut tx, &d.category).await?;
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,1270))")
        .bind(&wallet)
        .execute(&mut *tx)
        .await?;
    let frequent:bool=sqlx::query_scalar("SELECT count(*)>=12 FROM report_entries WHERE wallet=$1 AND created_at>now()-interval '1 hour'").bind(&wallet).fetch_one(&mut *tx).await?;
    if frequent {
        return Err(ApiError::BadRequest(
            "Hourly report limit reached. Please try again later.",
        ));
    }
    let target_key = format!(
        "{}:{genesis}:{}:{}:{}:{}",
        cfg.chain_id, t.kind, t.address, t.token_id, d.category
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,1271))")
        .bind(target_key)
        .execute(&mut *tx)
        .await?;
    let active:Option<String>=sqlx::query_scalar("SELECT id::text FROM report_cases WHERE chain_id=$1 AND genesis=$2 AND kind=$3 AND address=$4 AND token_id=$5 AND category=$6 AND status IN ('open','reviewing','proposed','needs_info') FOR UPDATE").bind(cfg.chain_id).bind(&genesis).bind(&t.kind).bind(&t.address).bind(&t.token_id).bind(&d.category).fetch_optional(&mut *tx).await?;
    let case = if !d.case_id.is_empty() {
        let owned:bool=sqlx::query_scalar("SELECT EXISTS(SELECT FROM report_cases c JOIN report_entries e ON e.case_id=c.id WHERE c.id=$1::text::uuid AND c.chain_id=$2 AND c.genesis=$3 AND c.kind=$4 AND c.address=$5 AND c.token_id=$6 AND c.category=$7 AND e.wallet=$8)").bind(&d.case_id).bind(cfg.chain_id).bind(&genesis).bind(&t.kind).bind(&t.address).bind(&t.token_id).bind(&d.category).bind(&wallet).fetch_one(&mut *tx).await?;
        if !owned {
            return Err(ApiError::Missing);
        }
        // Evidence is added to the current investigation if another case has since opened.
        active.unwrap_or_else(|| d.case_id.clone())
    } else if let Some(case) = active {
        case
    } else {
        sqlx::query_scalar("INSERT INTO report_cases(chain_id,genesis,kind,address,token_id,category,snapshot,snapshot_image,snapshot_mime) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id::text")
            .bind(cfg.chain_id).bind(genesis).bind(&t.kind).bind(&t.address).bind(&t.token_id).bind(&d.category).bind(snap.info).bind(snap.image).bind(snap.mime).fetch_one(&mut *tx).await?
    };
    let added=sqlx::query("INSERT INTO report_entries(case_id,wallet,digest,email,description,evidence_url,tx_hash,block_number,screenshot,proof_method,signed_message_hash,proof_block) VALUES($1::text::uuid,$2,$3,nullif($4,''),$5,nullif($6,''),nullif($7,''),$8,$9,$10,$11,$12) ON CONFLICT DO NOTHING")
        .bind(&case).bind(wallet).bind(digest).bind(d.email).bind(d.description).bind(d.evidence_url).bind(d.tx_hash).bind(d.block_number).bind(image).bind(method).bind(message_hash).bind(block).execute(&mut *tx).await?.rows_affected()>0;
    if added {
        sqlx::query("UPDATE report_cases SET version=version+1, updated_at=now(),status=CASE WHEN status IN ('resolved','dismissed','needs_info','proposed') THEN 'open' ELSE status END, proposal=NULL WHERE id=$1::text::uuid").bind(&case).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(json!({"id":case,"evidenceAdded":added})))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Draft {
        serde_json::from_value(json!({
            "target":{"kind":"nft","address":"0x1111111111111111111111111111111111111111","tokenId":"001"},
            "category":"phishing","description":"A link in the description points to another project."
        })).unwrap()
    }

    #[test]
    fn signatures_bind_target_and_optional_evidence_to_canonical_values() {
        let normalized = draft().clean().ok().unwrap();
        assert_eq!(normalized.target.token_id, "1");
        let mut evidence = draft();
        evidence.email = "staff@example.org".to_owned();
        assert_ne!(normalized.digest(), evidence.clean().ok().unwrap().digest());
        let mut changed = draft();
        changed.target.token_id = "2".to_owned();
        assert_ne!(normalized.digest(), changed.clean().ok().unwrap().digest());
    }

    #[test]
    fn check_target_scope_and_evidence_before_issuing_a_challenge() {
        let mut collection = draft();
        collection.target.kind = "collection".to_owned();
        assert!(collection.clean().is_err());
        let mut invalid = draft();
        invalid.evidence_url = "https://user:pass@example.org/".to_owned();
        assert!(invalid.clean().is_err());
        assert!(screenshot(STANDARD.encode(b"unrecognized image")).is_err());
    }
}
