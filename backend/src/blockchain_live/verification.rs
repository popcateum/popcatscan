use std::{sync::LazyLock, time::Duration};

use alloy_primitives::{Bytes, keccak256};
use anyhow::{Context, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    routing::{get, post},
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::{FromRow, PgPool};

use super::{NODE, Node, VERIFIED_CANONICAL};
use crate::api::{Config, normalize_hex};

const MAX_INPUT: usize = 4 * 1024 * 1024;
const QUEUE_LOCK: i64 = 1346589533;
static HTTP: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(55))
        .build()
        .expect("build compiler client")
});

type WebError = (StatusCode, Json<Value>);
type WebResult = std::result::Result<Json<Value>, WebError>;

fn error(status: StatusCode, message: &str) -> WebError {
    (status, Json(json!({ "error": message })))
}

fn db_error(err: sqlx::Error) -> WebError {
    tracing::error!(%err, "contract verification database unavailable");
    error(
        StatusCode::SERVICE_UNAVAILABLE,
        "Verification database is unavailable",
    )
}

pub(super) fn router() -> Router<Config> {
    Router::new()
        .route("/api/verification", post(submit))
        .route("/api/verification/compilers", get(compilers))
        .route("/api/verification/{id}", get(status))
        .layer(DefaultBodyLimit::max(MAX_INPUT + 128 * 1024))
}

fn compiler_url() -> Option<String> {
    std::env::var("COMPILER_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
}

async fn versions(cfg: &Config) -> std::result::Result<Vec<String>, WebError> {
    let unavailable = || {
        error(
            StatusCode::SERVICE_UNAVAILABLE,
            "The live Solidity compiler is unavailable",
        )
    };
    let url = compiler_url()
        .filter(|_| NODE.is_some())
        .ok_or_else(unavailable)?;
    let live: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')",
    )
    .fetch_one(&cfg.db)
    .await
    .map_err(db_error)?;
    if !live {
        return Err(error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Verification requires a live indexed chain",
        ));
    }
    HTTP.get(format!("{url}/compilers"))
        .timeout(Duration::from_secs(3))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| unavailable())?
        .json()
        .await
        .map_err(|_| unavailable())
}

async fn compilers(State(cfg): State<Config>) -> WebResult {
    Ok(Json(json!({ "versions": versions(&cfg).await? })))
}

#[derive(Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct Submission {
    address: String,
    compiler: String,
    contract: String,
    input: Value,
    constructor_arguments: Option<String>,
}

async fn submit(State(cfg): State<Config>, Json(mut s): Json<Submission>) -> WebResult {
    let bad = |msg| error(StatusCode::BAD_REQUEST, msg);
    s.address = normalize_hex(&s.address, 40).map_err(|_| bad("Invalid contract address"))?;
    let (path, name) = s
        .contract
        .rsplit_once(':')
        .ok_or_else(|| bad("Use source.sol:Contract as the contract target"))?;
    if s.contract.len() > 1024
        || name.is_empty()
        || path.is_empty()
        || s.contract.chars().any(char::is_control)
    {
        return Err(bad("Invalid contract target"));
    }
    let sources = s.input["sources"]
        .as_object()
        .ok_or_else(|| bad("Inline Solidity sources are required"))?;
    if s.input["language"] != "Solidity"
        || !sources.contains_key(path)
        || sources
            .values()
            .any(|v| v["content"].as_str().is_none() || v.get("urls").is_some())
    {
        return Err(bad(
            "Supply Solidity Standard JSON with inline source content, including the selected contract",
        ));
    }
    if let Some(args) = &s.constructor_arguments {
        let raw = args.strip_prefix("0x").unwrap_or(args);
        if !raw.len().is_multiple_of(64) || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad(
                "Expected ABI-encoded constructor arguments in hexadecimal",
            ));
        }
        s.constructor_arguments =
            (!raw.is_empty()).then(|| format!("0x{}", raw.to_ascii_lowercase()));
    }
    let bytes = serde_json::to_vec(&s).map_err(|_| bad("Invalid source input"))?;
    if bytes.len() > MAX_INPUT {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Source submission exceeds 4 MiB",
        ));
    }
    let available = versions(&cfg).await?;
    if !available.iter().any(|version| {
        *version == s.compiler
            || version.split_once('+').map(|(release, _)| release) == Some(s.compiler.as_str())
    }) {
        return Err(bad("Unsupported compiler release"));
    }
    let fingerprint = keccak256(bytes).to_string();
    let mut db = cfg.db.begin().await.map_err(db_error)?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(QUEUE_LOCK)
        .execute(&mut *db)
        .await
        .map_err(db_error)?;
    let existing: Option<String> = sqlx::query_scalar("SELECT id::text FROM contract_verification_jobs WHERE fingerprint=$1 AND status IN ('queued','running')")
        .bind(&fingerprint).fetch_optional(&mut *db).await.map_err(db_error)?;
    if let Some(id) = existing {
        return Ok(Json(json!({"id":id})));
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM contract_verification_jobs WHERE status IN ('queued','running')",
    )
    .fetch_one(&mut *db)
    .await
    .map_err(db_error)?;
    if count >= 16 {
        return Err(error(
            StatusCode::TOO_MANY_REQUESTS,
            "Verification queue is full. Retry shortly.",
        ));
    }
    let id: String = sqlx::query_scalar(
        "INSERT INTO contract_verification_jobs(address,compiler,target,compiler_input,fingerprint,constructor_arguments)
        VALUES($1,$2,$3,$4,$5,$6) RETURNING id::text",
    )
    .bind(s.address)
    .bind(s.compiler)
    .bind(s.contract)
    .bind(s.input)
    .bind(fingerprint)
    .bind(s.constructor_arguments)
    .fetch_one(&mut *db)
    .await
    .map_err(db_error)?;
    db.commit().await.map_err(db_error)?;
    Ok(Json(json!({"id":id})))
}

async fn status(State(cfg): State<Config>, Path(id): Path<String>) -> WebResult {
    let valid = id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        });
    let missing = || error(StatusCode::NOT_FOUND, "Verification request was not found");
    if !valid {
        return Err(missing());
    }
    let row = sqlx::query_scalar(&format!("SELECT jsonb_build_object('address',j.address,'contract',j.target,'compiler',j.compiler,
      'status',CASE WHEN j.status='verified' AND NOT EXISTS(SELECT 1 {VERIFIED_CANONICAL} WHERE v.address=j.address AND v.code_hash=j.code_hash)
      THEN 'superseded' ELSE j.status END, 'message',j.message,
      'matchType',CASE WHEN j.status='verified' THEN
          CASE WHEN j.exact_match THEN 'Exact Match' ELSE 'Runtime Match' END END)
      FROM contract_verification_jobs j WHERE j.id=$1::text::uuid"))
        .bind(id).fetch_optional(&cfg.db).await.map_err(db_error)?.ok_or_else(missing)?;
    Ok(Json(row))
}

#[derive(FromRow)]
struct Job {
    id: String,
    lease: String,
    #[sqlx(flatten)]
    submission: Submission,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Match {
    version: String,
    source_paths: Vec<String>,
    immutable: Value,
    abi: Vec<Value>,
    creation: Option<String>,
    arguments: Option<String>,
}

#[derive(FromRow)]
struct Anchor {
    number: i64,
    hash: String,
    genesis: String,
}

async fn deployed(cfg: &Config, node: &Node, address: &str) -> anyhow::Result<(Anchor, Bytes)> {
    let a: Anchor = sqlx::query_as("SELECT number,hash,(SELECT value FROM explorer_meta WHERE key='genesis_hash') AS genesis
      FROM blocks WHERE EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
      AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1) ORDER BY number DESC LIMIT 1")
        .bind(cfg.chain_id.to_string()).fetch_optional(&cfg.db).await?.context("No live indexed block is available")?;
    node.check_chain(cfg.chain_id)
        .await
        .map_err(|_| anyhow::anyhow!("RPC chain ID check failed"))?;
    let genesis = node
        .rpc("eth_getBlockByNumber", json!(["0x0", false]))
        .await
        .map_err(|_| anyhow::anyhow!("RPC genesis unavailable"))?;
    ensure!(
        genesis["hash"].as_str() == Some(a.genesis.as_str()),
        "RPC genesis differs from the indexed chain"
    );
    let code = node
        .rpc(
            "eth_getCode",
            json!([address,{"blockHash":a.hash,"requireCanonical":true}]),
        )
        .await
        .map_err(|_| {
            anyhow::anyhow!("Canonical runtime is unavailable. Retry when the node is ready.")
        })?;
    let code: Bytes = code
        .as_str()
        .and_then(|raw| raw.parse().ok())
        .context("Invalid RPC runtime bytecode")?;
    ensure!(
        !code.is_empty(),
        "No deployed contract code at this address"
    );
    Ok((a, code))
}

async fn verify(
    cfg: &Config,
    url: &str,
    submission: &Submission,
) -> anyhow::Result<(Anchor, Bytes, Match)> {
    let node = NODE.as_ref().context("RPC is unavailable")?;
    let (_, code) = deployed(cfg, node, &submission.address).await?;
    let response = HTTP.post(format!("{url}/verify"))
        .json(&json!({"runtime":code,"compiler":submission.compiler,"contract":submission.contract,"input":submission.input, "constructorArguments":submission.constructor_arguments}))
        .send().await.context("Compiler service did not respond")?;
    if !response.status().is_success() {
        let message = response
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_owned));
        anyhow::bail!(
            "{}",
            message
                .as_deref()
                .unwrap_or("Compilation failed; retry shortly")
        );
    }
    let matched: Match = response.json().await.context("Invalid compiler response")?;
    ensure!(
        compiler_matches(&submission.compiler, &matched.version),
        "Unexpected compiler release"
    );
    let (anchor, current_code) = deployed(cfg, node, &submission.address).await?;
    ensure!(
        code == current_code,
        "Contract runtime changed during compilation. Resubmit to verify its current code."
    );
    Ok((anchor, code, matched))
}

fn compiler_matches(requested: &str, actual: &str) -> bool {
    if requested.contains("+commit.") {
        actual.split(".Emscripten").next() == Some(requested)
    } else {
        actual.starts_with(&format!("{requested}+commit."))
    }
}

#[cfg(test)]
mod compiler_tests {
    use super::compiler_matches;

    #[test]
    fn compiler_build_must_match_including_commit() {
        let actual = "0.8.30+commit.73712a01.Emscripten.clang";
        assert!(compiler_matches("0.8.30+commit.73712a01", actual));
        assert!(compiler_matches("0.8.30", actual));
        assert!(!compiler_matches("0.8.30+commit.00000000", actual));
        assert!(!compiler_matches("0.8.3", actual));
    }
}

async fn process(cfg: &Config, url: &str, job: Job) -> anyhow::Result<()> {
    let submission = job.submission;
    let outcome = verify(cfg, url, &submission).await;
    let mut db = cfg.db.begin().await?;
    let owned = sqlx::query("SELECT 1 FROM contract_verification_jobs WHERE id=$1::text::uuid AND lease=$2::text::uuid FOR UPDATE")
        .bind(&job.id).bind(&job.lease).fetch_optional(&mut *db).await?.is_some();
    if !owned {
        return Ok(());
    }
    let mut code_hash = None;
    let mut exact_match = false;
    let mut message = None;
    match outcome {
        Err(err) => message = Some(err.to_string().chars().take(1500).collect::<String>()),
        Ok((anchor, code, matched)) => {
            let (path, name) = submission
                .contract
                .rsplit_once(':')
                .context("Missing contract target")?;
            let sources: Map<String, Value> = matched
                .source_paths
                .into_iter()
                .map(|path| {
                    let value = submission.input["sources"][&path]["content"]
                        .as_str()
                        .context("Compiler reported an unknown source")?;
                    Ok((path, Value::String(value.to_owned())))
                })
                .collect::<anyhow::Result<_>>()?;
            let digest = keccak256(&code).to_string();
            // The live reader joins this same (number,hash). Hold the anchor stable until the result is committed.
            let canonical =
                sqlx::query_scalar::<_, bool>("SELECT public.lock_canonical_block($2,$1)")
                    .bind(anchor.number)
                    .bind(&anchor.hash)
                    .fetch_one(&mut *db)
                    .await?;
            let creation_tx: Option<String> =
                sqlx::query_scalar("SELECT public.match_contract_creation($1,$2,$3,$4)")
                    .bind(&submission.address)
                    .bind(anchor.number)
                    .bind(&matched.creation)
                    .bind(&matched.arguments)
                    .fetch_one(&mut *db)
                    .await?;
            if !canonical {
                message =
                    Some("The verification block was reorganized. Resubmit to retry.".to_owned());
            } else if submission.constructor_arguments.is_some() && creation_tx.is_none() {
                message = Some("No indexed direct deployment matches the creation code and supplied constructor arguments.".to_owned());
            } else {
                let arguments = creation_tx.as_ref().and(matched.arguments);
                let creation = creation_tx.as_ref().and(matched.creation);
                let saved = sqlx::query("INSERT INTO live_verified_contracts(address,name,compiler,block_number,block_hash,code_hash,
                    source_path,sources,compiler_input,immutable_values,abi,creation_tx_hash,constructor_arguments,creation_prefix)
                    VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,left($14,66))
                    ON CONFLICT(address) DO UPDATE SET name=EXCLUDED.name,compiler=EXCLUDED.compiler,verified_at=now(),
                    block_number=EXCLUDED.block_number,block_hash=EXCLUDED.block_hash,code_hash=EXCLUDED.code_hash,
                    source_path=EXCLUDED.source_path,sources=EXCLUDED.sources,compiler_input=EXCLUDED.compiler_input,
                    immutable_values=EXCLUDED.immutable_values,abi=EXCLUDED.abi,
                    creation_tx_hash=EXCLUDED.creation_tx_hash,constructor_arguments=EXCLUDED.constructor_arguments,
                    creation_prefix=EXCLUDED.creation_prefix
                    WHERE live_verified_contracts.code_hash <> EXCLUDED.code_hash
                       OR (live_verified_contracts.creation_tx_hash IS NULL AND EXCLUDED.creation_tx_hash IS NOT NULL)
                       OR NOT EXISTS (SELECT FROM blocks WHERE hash=live_verified_contracts.block_hash
                                      AND number=live_verified_contracts.block_number)")
                    .bind(&submission.address).bind(name).bind(matched.version).bind(anchor.number).bind(anchor.hash)
                    .bind(&digest).bind(path).bind(Value::Object(sources)).bind(submission.input).bind(matched.immutable)
                    .bind(Value::Array(matched.abi)).bind(&creation_tx).bind(arguments).bind(creation)
                    .execute(&mut *db).await?.rows_affected();
                if saved == 1 {
                    code_hash = Some(digest);
                    exact_match = creation_tx.is_some();
                } else {
                    message = Some(
                        "This runtime already has an equal or stronger verification.".to_owned(),
                    );
                }
            }
        }
    }
    sqlx::query(
        "UPDATE contract_verification_jobs SET status=$2, message=$3, code_hash=$4, exact_match=$5,
      compiler_input=NULL,constructor_arguments=NULL,lease=NULL,updated_at=now() WHERE id=$1::text::uuid",
    )
    .bind(job.id)
    .bind(if code_hash.is_some() {
        "verified"
    } else {
        "failed"
    })
    .bind(message)
    .bind(code_hash)
    .bind(exact_match)
    .execute(&mut *db)
    .await?;
    db.commit().await?;
    Ok(())
}

async fn next(pool: &PgPool) -> anyhow::Result<Option<Job>> {
    Ok(sqlx::query_as("UPDATE contract_verification_jobs SET status='running',updated_at=now(),lease=gen_random_uuid()
       WHERE id=(SELECT id FROM contract_verification_jobs WHERE status='queued' OR (status='running' AND updated_at < now()-interval '3 minutes')
       ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1)
       RETURNING id::text,lease::text,address,compiler,target AS contract,compiler_input AS input,constructor_arguments").fetch_optional(pool).await?)
}

/// Restore only missing ABIs. A failed or concurrent verification must not replace
/// an existing certification, move its original anchor, or affect another address.
pub(crate) async fn backfill_abis(cfg: &Config) -> anyhow::Result<()> {
    let url = compiler_url().context("Set COMPILER_URL to the matching compiler service")?;
    let mut cursor = String::new();
    let mut failures = 0;
    loop {
        // Read a single full compiler input at a time; the registry can be large.
        let record: Option<Submission> = sqlx::query_as(&format!(
            "SELECT v.address, split_part(v.compiler,'+',1) AS compiler,
                    v.source_path || ':' || v.name AS contract, v.compiler_input AS input, NULL::text AS constructor_arguments
             {VERIFIED_CANONICAL} WHERE v.address>$1 AND v.abi IS NULL
             ORDER BY v.address LIMIT 1"
        ))
        .bind(&cursor)
        .fetch_optional(&cfg.db)
        .await?;
        let Some(record) = record else { break };
        cursor.clone_from(&record.address);
        let result = async {
            let (anchor, code, matched) = verify(cfg, &url, &record).await?;
            let mut db = cfg.db.begin().await?;
            // The repeated conditions reject intervening updates and forks. A matching
            // historical source record alone is insufficient if today's runtime changed.
            let changed = sqlx::query(
                "UPDATE live_verified_contracts v SET abi=$1
                 WHERE v.address=$2 AND v.abi IS NULL AND v.code_hash=$3
                   AND v.compiler_input=$4 AND v.source_path || ':' || v.name=$5
                   AND split_part(v.compiler,'+',1)=$6
                   AND public.lock_canonical_block(v.block_hash,v.block_number)
                   AND public.lock_canonical_block($8,$7)",
            )
            .bind(Value::Array(matched.abi))
            .bind(&record.address)
            .bind(keccak256(code).to_string())
            .bind(&record.input)
            .bind(&record.contract)
            .bind(&record.compiler)
            .bind(anchor.number)
            .bind(anchor.hash)
            .execute(&mut *db)
            .await?
            .rows_affected();
            ensure!(
                changed == 1,
                "Record, runtime or canonical block changed; recheck the address"
            );
            db.commit().await?;
            anyhow::Ok(())
        }
        .await;
        match result {
            Ok(()) => println!("Restored ABI for {} ({})", record.address, record.contract),
            Err(err) => {
                eprintln!("{}: {err:#}", record.address);
                failures += 1;
            }
        }
    }
    ensure!(failures == 0, "{failures} ABI restorations failed");
    Ok(())
}

pub(crate) fn start(cfg: &Config) {
    let Some(url) = compiler_url().filter(|_| NODE.is_some()) else {
        return;
    };
    let cfg = cfg.clone();
    tokio::spawn(async move {
        let mut cleanup = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tokio::select! {
                _ = cleanup.tick() => {
                    if let Err(err) = sqlx::query("DELETE FROM contract_verification_jobs WHERE status IN ('failed','verified') AND updated_at < now()-interval '7 days'")
                        .execute(&cfg.db).await { tracing::warn!(%err,"verification ticket cleanup failed"); }
                },
                _ = tokio::time::sleep(Duration::from_secs(1)) => {
                    let result = match next(&cfg.db).await {
                        Ok(Some(job)) => process(&cfg, &url, job).await,
                        Ok(None) => Ok(()),
                        Err(err) => Err(err)
                    };
                    if let Err(err) = result { tracing::warn!(%err, "verification worker interrupted"); }
                },
            }
        }
    });
}
