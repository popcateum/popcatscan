use super::*;
use alloy_primitives::{Bytes, keccak256};
use futures_util::TryStreamExt;
use sqlx::Row;

fn shingles(bytes: &[u8]) -> Vec<i64> {
    // Compare executable opcode sequences independently of PUSH immediates.
    let mut end = bytes.len();
    if let Some(last) = bytes.last_chunk::<2>() {
        let length = u16::from_be_bytes(*last) as usize;
        if length + 2 < end && (0xa0..=0xbf).contains(&bytes[end - length - 2]) {
            let candidate = &bytes[end - length - 2..end - 2];
            if [b"ipfs".as_slice(), b"solc", b"bzzr0", b"bzzr1"]
                .iter()
                .any(|key| candidate.windows(key.len()).any(|x| x == *key))
            {
                end -= length + 2;
            }
        }
    }
    let mut pc = 0;
    let mut ops = Vec::new();
    while pc < end {
        let op = bytes[pc];
        ops.push(op);
        pc += 1 + if (0x60..=0x7f).contains(&op) {
            (op - 0x5f) as usize
        } else {
            0
        };
    }
    if ops.is_empty() {
        return vec![];
    }
    let mut set: Vec<i64> = ops
        .windows(4.min(ops.len()))
        .map(|w| w.iter().fold(1i64, |n, b| (n << 8) | *b as i64))
        .collect();
    set.sort_unstable();
    set.dedup();
    set
}

fn overlap(a: &[i64], b: &[i64]) -> f64 {
    let (mut i, mut j, mut common) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Equal => {
                common += 1;
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
        }
    }
    common as f64 / (a.len() + b.len() - common).max(1) as f64
}

async fn code(cfg: &Config, address: &str, hash: &str) -> Result<Bytes> {
    let rpc = cfg.inspector.as_ref().ok_or(ApiError::RpcUnavailable)?;
    let raw = rpc
        .rpc_response(
            "eth_getCode",
            json!([address,{"blockHash":hash,"requireCanonical":true}]),
        )
        .await?;
    let bytes: Bytes = raw["result"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or(ApiError::RpcUnavailable)?;
    if bytes.is_empty() {
        return Err(ApiError::BadRequest(
            "No deployed runtime bytecode at this address.",
        ));
    }
    Ok(bytes)
}
async fn head(cfg: &Config) -> Result<String> {
    sqlx::query_scalar("SELECT hash FROM blocks WHERE EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
       AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1) ORDER BY number DESC LIMIT 1").bind(cfg.chain_id.to_string())
       .fetch_optional(&cfg.db).await?.ok_or(ApiError::RpcUnavailable)
}

pub fn start(cfg: &Config) {
    if cfg.inspector.is_none() {
        return;
    }
    let cfg = cfg.clone();
    tokio::spawn(async move {
        loop {
            if let Err(e) = index(&cfg).await {
                tracing::warn!(%e,"unable to update contract similarity index");
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}
async fn index(cfg: &Config) -> anyhow::Result<()> {
    let mut cursor = String::new();
    let current = head(cfg).await.ok();
    loop {
        let rows:Vec<(String,String,String)>=sqlx::query_as("SELECT v.address,v.code_hash,v.block_hash FROM live_verified_contracts v
            JOIN blocks b ON (b.number,b.hash)=(v.block_number,v.block_hash)
            WHERE NOT EXISTS(SELECT FROM contract_opcode_fingerprints f WHERE f.code_hash=v.code_hash)
            AND v.address>$1 ORDER BY v.address LIMIT 32").bind(&cursor).fetch_all(&cfg.db).await?;
        if rows.is_empty() {
            break;
        }
        for (address, expected, at) in rows {
            cursor.clone_from(&address);
            let bytes = match code(cfg, &address, &at).await {
                Ok(bytes) => bytes,
                Err(_) => match &current {
                    Some(h) => match code(cfg, &address, h).await {
                        Ok(b) => b,
                        Err(_) => continue,
                    },
                    None => continue,
                },
            };
            if keccak256(&bytes).to_string() != expected {
                continue;
            }
            sqlx::query("INSERT INTO contract_opcode_fingerprints(code_hash,shingles) VALUES($1,$2) ON CONFLICT DO NOTHING")
            .bind(expected).bind(shingles(&bytes)).execute(&cfg.db).await?;
        }
    }
    Ok(())
}

#[derive(Deserialize)]
pub(super) struct Similar {
    address: String,
    level: Option<String>,
}
pub(super) async fn search(
    State(cfg): State<Config>,
    Query(query): Query<Similar>,
) -> Result<Json<Value>> {
    let addr = normalize_hex(query.address.trim(), 40)?;
    let level = query.level.as_deref().unwrap_or("all");
    if !matches!(level, "all" | "exact" | "high" | "medium" | "low") {
        return Err(ApiError::BadRequest("Unknown similarity level."));
    }
    let at = head(&cfg).await?;
    let base = code(&cfg, &addr, &at).await?;
    let code_hash = keccak256(&base).to_string();
    let fingerprint = shingles(&base);
    let mut rows = sqlx::query(
        "SELECT v.name,v.address,v.code_hash,f.shingles FROM live_verified_contracts v
         JOIN blocks b ON (b.number,b.hash)=(v.block_number,v.block_hash)
         LEFT JOIN contract_opcode_fingerprints f ON f.code_hash=v.code_hash WHERE v.address<>$1",
    )
    .bind(&addr)
    .fetch(&cfg.db);
    let mut results = Vec::new();
    let (mut checked, mut total, mut matches) = (0, 0, 0);
    while let Some(row) = rows.try_next().await? {
        total += 1;
        let exact = row.get::<&str, _>("code_hash") == code_hash;
        let score = if exact {
            1.0
        } else if let Some(other) = row.get::<Option<Vec<i64>>, _>("shingles") {
            overlap(&fingerprint, &other)
        } else {
            continue;
        };
        checked += 1;
        let band = if exact {
            "exact"
        } else if score >= 0.75 {
            "high"
        } else if score >= 0.5 {
            "medium"
        } else if score >= 0.25 {
            "low"
        } else {
            continue;
        };
        if level != "all" && level != band {
            continue;
        }
        matches += 1;
        results.push((
            (score * 10000.0).round() as u32,
            exact,
            row.get::<String, _>("address"),
            row.get::<String, _>("name"),
            band,
        ));
        if results.len() > 100 {
            results.sort_unstable_by(|a, b| b.cmp(a));
            results.truncate(50);
        }
    }
    results.sort_unstable_by(|a, b| b.cmp(a));
    results.truncate(50);
    let items=results.into_iter().map(|(score,_,address,name,band)|json!({"score":score as f64/100.0,"level":band,"address":address,"name":name})).collect::<Vec<_>>();
    Ok(Json(
        json!({"items":items,"checked":checked,"total":total,"matches":matches,"blockHash":at}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_compare_instructions_separately_from_exact_runtime_hashes() {
        let a = [0x60, 0x01, 0x60, 0x02, 0x01, 0x00];
        let b = [0x60, 0x05, 0x60, 0x03, 0x01, 0x00];
        assert_ne!(keccak256(a), keccak256(b));
        assert_eq!(overlap(&shingles(&a), &shingles(&b)), 1.0);
        assert_eq!(
            overlap(
                &shingles(&a),
                &shingles(&[0x60, 0x01, 0x60, 0x02, 0x03, 0x00])
            ),
            0.0
        );
        let mut metadata = a.to_vec();
        metadata.extend_from_slice(b"\xa1\x64solc\x43\x00\x08\x1e\x00\x0a");
        assert_eq!(shingles(&metadata), shingles(&a));
    }
}
