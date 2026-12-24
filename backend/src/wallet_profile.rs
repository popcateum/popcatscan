use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};

use crate::{
    api::{ApiError, Config, Result, find_address, normalize_hex, snapshot},
    inspector::WalletState,
};

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/address/{address}/profile", get(profile))
        .route(
            "/api/address/{address}/internal",
            get(crate::wallet_internal::list),
        )
}

#[derive(FromRow)]
struct Coverage {
    block_number: Option<i64>,
    block_hash: Option<String>,
    from_genesis: bool,
    receipts_complete: bool,
    data_mode: Option<String>,
    chain_id: Option<String>,
    chain_name: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransactionRef {
    hash: String,
    block_number: i64,
    timestamp: i64,
    from: String,
    to: Option<String>,
    value: String,
}

enum Milestone {
    FirstSent,
    LatestSent,
    FundedBy,
}

async fn milestone(
    db: &mut PgConnection,
    address: &str,
    kind: Milestone,
) -> Result<Option<TransactionRef>> {
    let (filter, order) = match kind {
        Milestone::FirstSent => ("t.from_address=$1", "ASC"),
        Milestone::LatestSent => ("t.from_address=$1", "DESC"),
        Milestone::FundedBy => (
            "t.to_address=$1 AND t.from_address<>$1 AND t.value>0 AND t.status IS TRUE",
            "ASC",
        ),
    };
    let sql = format!(
        r#"SELECT t.hash, t.block_number, b.timestamp, t.from_address AS "from",
                  t.to_address AS "to", t.value::text AS value
           FROM (SELECT hash, block_number, transaction_index, from_address, to_address, value
                 FROM transactions t WHERE {filter}
                 ORDER BY block_number {order}, transaction_index {order} LIMIT 1) t
           JOIN blocks b ON b.number=t.block_number"#
    );
    Ok(sqlx::query_as(&sql)
        .bind(address)
        .fetch_optional(db)
        .await?)
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct ContractCreator {
    deployer: String,
    tx_hash: String,
    timestamp: i64,
}

async fn contract_creator(db: &mut PgConnection, address: &str) -> Result<Option<ContractCreator>> {
    Ok(sqlx::query_as(
        "SELECT c.deployer, c.tx_hash, b.timestamp
         FROM (
             SELECT c.deployer, c.tx_hash, c.block_number, t.transaction_index, -1 AS position
             FROM more_contract_creations c JOIN transactions t ON t.hash=c.tx_hash
             WHERE c.address=$1
             UNION ALL
             SELECT c.data->>'from', t.hash, c.block_number, t.transaction_index, c.position
             FROM wallet_internal_calls c
             JOIN transactions t ON t.hash=c.data->>'hash' AND t.block_number=c.block_number
             WHERE c.data->>'to'=$1 AND c.data->>'type' IN ('CREATE', 'CREATE2')
               AND c.data->'success'='true'::jsonb
             ORDER BY block_number DESC, transaction_index DESC, position DESC LIMIT 1
         ) c JOIN blocks b ON b.number=c.block_number",
    )
    .bind(address)
    .fetch_optional(db)
    .await?)
}

#[derive(FromRow, Serialize)]
struct TokenTracker {
    standard: String,
    name: Option<String>,
    symbol: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Holding {
    contract_address: String,
    name: Option<String>,
    symbol: Option<String>,
    standard: String,
    decimals: Option<i16>,
    token_id: Option<String>,
    amount: String,
}

async fn holdings(db: &mut PgConnection, address: &str) -> Result<Vec<Holding>> {
    // The zero address is the virtual source/sink for mint and burn events.
    if address == "0x0000000000000000000000000000000000000000" {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_as(
        "WITH movements AS (
            SELECT contract_address, token_id, amount AS delta FROM token_transfers
            WHERE to_address=$1 AND from_address<>$1
            UNION ALL
            SELECT contract_address, token_id, -amount AS delta FROM token_transfers
            WHERE from_address=$1 AND to_address<>$1
         ), balances AS (
            SELECT contract_address, token_id, sum(delta) AS amount FROM movements
            GROUP BY contract_address, token_id HAVING sum(delta)>0
         )
         SELECT b.contract_address, t.name, t.symbol, t.standard, t.decimals,
                b.token_id::text, b.amount::text
         FROM balances b JOIN tokens t ON t.address=b.contract_address
         ORDER BY t.standard, lower(coalesce(t.name, t.symbol, t.address)), b.contract_address, b.token_id",
    )
    .bind(address)
    .fetch_all(db)
    .await?)
}

async fn profile(State(cfg): State<Config>, Path(raw): Path<String>) -> Result<Json<Value>> {
    let id = normalize_hex(&raw, 40)?;
    let checksum = id
        .parse::<alloy_primitives::Address>()
        .map_err(|_| ApiError::BadRequest("Invalid wallet address"))?
        .to_checksum(None);
    let mut db = snapshot(&cfg.db).await?;
    let coverage: Coverage = sqlx::query_as(
        "SELECT b.number AS block_number, b.hash AS block_hash,
                coalesce(b.number = totals.total_blocks-1, false) AS from_genesis,
                NOT EXISTS(SELECT FROM token_backfill_queue) AS receipts_complete,
                (SELECT value FROM explorer_meta WHERE key='data_mode') AS data_mode,
                (SELECT value FROM explorer_meta WHERE key='chain_id') AS chain_id,
                coalesce((SELECT display_name FROM admin_brand_versions ORDER BY revision DESC LIMIT 1),(SELECT value FROM explorer_meta WHERE key='chain_name')) AS chain_name
         FROM chain_totals totals LEFT JOIN
           (SELECT number,hash FROM blocks ORDER BY number DESC LIMIT 1) b ON TRUE",
    )
    .fetch_one(&mut *db)
    .await?;
    let address = find_address(&mut db, id.clone(), false).await?;
    let first = milestone(&mut db, &id, Milestone::FirstSent).await?;
    let latest = milestone(&mut db, &id, Milestone::LatestSent).await?;
    let funder = milestone(&mut db, &id, Milestone::FundedBy).await?;
    let creator = contract_creator(&mut db, &id).await?;
    let tracker = if address.token_standard.is_some() {
        sqlx::query_as::<_, TokenTracker>(
            "SELECT standard, name, symbol FROM tokens WHERE address=$1",
        )
        .bind(&id)
        .fetch_optional(&mut *db)
        .await?
    } else {
        None
    };
    let holdings = holdings(&mut db, &id).await?;
    db.commit().await?;

    let chain_id = coverage
        .chain_id
        .map(|id| id.parse::<i64>())
        .transpose()
        .map_err(|_| ApiError::InvalidChainId)?
        .unwrap_or(cfg.chain_id);
    let mode = coverage.data_mode.as_deref().unwrap_or("empty");
    let state = match (&cfg.inspector, coverage.block_hash.as_deref(), mode) {
        (Some(inspector), Some(hash), "live") => inspector.wallet_state(chain_id, &id, hash).await,
        _ => WalletState::default(),
    };
    Ok(Json(json!({
        "address": address.address, "checksumAddress": checksum,
        "transactionCount": address.transaction_count,
        "systemLabel": address.system_label, "verifiedContract": address.verified_contract, "tokenStandard": address.token_standard,
        "contractCreator": creator, "tokenTracker": tracker,
        "chainId": chain_id, "chainName": coverage.chain_name.unwrap_or(cfg.chain_name),
        "dataMode": mode, "blockNumber": coverage.block_number, "fromGenesis": coverage.from_genesis,
        "balanceWei": state.balance_wei, "nonce": state.nonce, "accountType": state.account_type,
        "firstSent": first, "latestSent": latest, "fundedBy": funder, "holdings": holdings,
        "holdingsComplete": coverage.from_genesis && coverage.receipts_complete
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn wallet_state_pins_canonical_hash_and_keeps_failed_reads_unknown() {
        const HASH: &str = "0xaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const WALLET: &str = "0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let handler = post(|Json(call): Json<Value>| async move {
            let result = match call["method"].as_str() {
                Some("eth_chainId") => json!("0x4bd"),
                method
                    if call["params"]
                        == json!([WALLET, {"blockHash": HASH, "requireCanonical": true}]) =>
                {
                    match method {
                        Some("eth_getBalance") => json!("0x22969324cc97ed475000"),
                        Some("eth_getCode") => json!(format!("0xef0100{}", &WALLET[2..])),
                        _ => {
                            return Json(
                                json!({"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"historical state unavailable"}}),
                            );
                        }
                    }
                }
                _ => Value::Null,
            };
            Json(json!({"jsonrpc":"2.0","id":1,"result":result}))
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/", handler))
                .await
                .unwrap();
        });
        let inspector = crate::inspector::Inspector::new(&endpoint).unwrap();
        let state = inspector.wallet_state(1213, WALLET, HASH).await;
        assert_eq!(
            state.balance_wei.as_deref(),
            Some("163338074853000000000000")
        );
        assert_eq!(state.account_type, Some("delegated"));
        assert!(state.nonce.is_none());
        let mismatch = inspector.wallet_state(1, WALLET, HASH).await;
        assert!(
            mismatch.balance_wei.is_none()
                && mismatch.account_type.is_none()
                && mismatch.nonce.is_none()
        );
        server.abort();
    }
}
