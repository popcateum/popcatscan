use std::collections::{HashMap, HashSet};

use alloy_primitives::{Address, U256, address};
use alloy_sol_types::{SolEvent, sol};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};

use crate::{
    events::RpcLog,
    rpc::{Node, Receipt, RpcBlock},
    store,
};

sol! {
    event DepositEvent(bytes pubkey, bytes withdrawalCredentials, bytes amount, bytes signature, bytes index);
    event UserOperationEvent(bytes32 indexed userOpHash, address indexed sender, address indexed paymaster,
        uint256 nonce, bool success, uint256 actualGasCost, uint256 actualGasUsed);
    event ETHBridgeInitiated(address indexed from, address indexed to, uint256 amount, bytes extraData);
    event ETHBridgeFinalized(address indexed from, address indexed to, uint256 amount, bytes extraData);
    event ERC20BridgeInitiated(address indexed localToken, address indexed remoteToken, address indexed from,
        address to, uint256 amount, bytes extraData);
    event ERC20BridgeFinalized(address indexed localToken, address indexed remoteToken, address indexed from,
        address to, uint256 amount, bytes extraData);
}

const ENTRY_POINTS: [Address; 4] = [
    address!("5ff137d4b0fdcd49dca30c7cf57e578a026d2789"),
    address!("0000000071727de22e5e9d8baf0edac6f37da032"),
    address!("4337084d9e255ff0702461cf8895ce9e3b5ff108"),
    address!("433709009b8330fda32311df1c2afa402ed8d009"),
];

#[derive(Default)]
struct Registry {
    deposits: HashSet<Address>,
    bridges: HashMap<Address, i64>,
}

impl Registry {
    async fn load(db: &mut PgConnection) -> Result<Self> {
        let rows: Vec<(String, Option<i64>)> = sqlx::query_as(
            "SELECT address, NULL::bigint FROM blockchain_deposit_contracts
             WHERE chain_id=(SELECT value::bigint FROM explorer_meta WHERE key='chain_id')
             UNION ALL SELECT address,remote_chain_id FROM blockchain_bridges
             WHERE chain_id=(SELECT value::bigint FROM explorer_meta WHERE key='chain_id')",
        )
        .fetch_all(db)
        .await?;
        let mut registry = Self::default();
        for (address, remote) in rows {
            let address = address.parse()?;
            if let Some(chain) = remote {
                registry.bridges.insert(address, chain);
            } else {
                registry.deposits.insert(address);
            }
        }
        Ok(registry)
    }
}

struct BridgeEvent {
    event: &'static str,
    from: Address,
    to: Address,
    local_token: Option<Address>,
    remote_token: Option<Address>,
    amount: U256,
}

fn bridge_event(log: &RpcLog) -> Option<BridgeEvent> {
    match *log.topics.first()? {
        ETHBridgeInitiated::SIGNATURE_HASH => {
            let e = log.decode::<ETHBridgeInitiated>()?;
            Some(BridgeEvent {
                event: "ETHBridgeInitiated",
                from: e.from,
                to: e.to,
                amount: e.amount,
                local_token: None,
                remote_token: None,
            })
        }
        ETHBridgeFinalized::SIGNATURE_HASH => {
            let e = log.decode::<ETHBridgeFinalized>()?;
            Some(BridgeEvent {
                event: "ETHBridgeFinalized",
                from: e.from,
                to: e.to,
                amount: e.amount,
                local_token: None,
                remote_token: None,
            })
        }
        ERC20BridgeInitiated::SIGNATURE_HASH => {
            let e = log.decode::<ERC20BridgeInitiated>()?;
            Some(BridgeEvent {
                event: "ERC20BridgeInitiated",
                from: e.from,
                to: e.to,
                amount: e.amount,
                local_token: Some(e.localToken),
                remote_token: Some(e.remoteToken),
            })
        }
        ERC20BridgeFinalized::SIGNATURE_HASH => {
            let e = log.decode::<ERC20BridgeFinalized>()?;
            Some(BridgeEvent {
                event: "ERC20BridgeFinalized",
                from: e.from,
                to: e.to,
                amount: e.amount,
                local_token: Some(e.localToken),
                remote_token: Some(e.remoteToken),
            })
        }
        _ => None,
    }
}

type Entry = (&'static str, Value);

const BUILDER_DEPOSIT: Address = address!("0000BFF46984E3725691FA540A8C7589300D8282");
const BUILDER_EXIT: Address = address!("000064D678505AD48F8CCB093BC65613800E8282");

// EIP-8282 logs are anonymous. Deposits log the big-endian input, before
// the queue converts the amount to little-endian for consensus processing.
fn builder_request(log: &RpcLog, sender: &str) -> Option<Entry> {
    use alloy_primitives::hex::encode_prefixed;
    let d = log.data.as_ref();
    let mut row = match (log.address, d.len()) {
        (BUILDER_DEPOSIT, 184) => json!({"event":"Deposit","publicKey":encode_prefixed(&d[..48]),
            "withdrawalCredentials":encode_prefixed(&d[48..80]),
            "amountGwei":u64::from_be_bytes(d[80..88].try_into().ok()?).to_string()}),
        (BUILDER_EXIT, 68) => json!({"event":"Exit","publicKey":encode_prefixed(&d[20..]),
            "sourceAddress":encode_prefixed(&d[..20])}),
        _ => return None,
    };
    row["txHash"] = json!(log.transaction_hash);
    row["logIndex"] = json!(log.log_index);
    row["from"] = json!(sender);
    row["to"] = json!(log.address);
    Some(("builder-requests", row))
}

fn log_entry(log: &RpcLog, from: &str, registry: &Registry) -> Option<Entry> {
    if log.topics.is_empty() {
        return builder_request(log, from);
    }
    let topic = log.topics.first()?;
    let tx_hash = log.transaction_hash;
    if *topic == DepositEvent::SIGNATURE_HASH && registry.deposits.contains(&log.address) {
        let e = log.decode::<DepositEvent>()?;
        if e.pubkey.len() != 48 || e.withdrawalCredentials.len() != 32 || e.signature.len() != 96 {
            return None;
        }
        let amount = u64::from_le_bytes(e.amount.as_ref().try_into().ok()?);
        let index = u64::from_le_bytes(e.index.as_ref().try_into().ok()?);
        return Some((
            "deposits",
            json!({"txHash":tx_hash,"logIndex":log.log_index,"from":from,
            "publicKey":e.pubkey,"withdrawalCredentials":e.withdrawalCredentials,"amountGwei":amount.to_string(),
            "index":index.to_string(),"depositContract":log.address}),
        ));
    }
    if *topic == UserOperationEvent::SIGNATURE_HASH && ENTRY_POINTS.contains(&log.address) {
        let e = log.decode::<UserOperationEvent>()?;
        return Some((
            "aa",
            json!({"txHash":tx_hash,"logIndex":log.log_index,"userOpHash":e.userOpHash,
            "sender":e.sender,"paymaster":(!e.paymaster.is_zero()).then_some(e.paymaster),
            "nonce":e.nonce.to_string(),"success":e.success,"actualGasCost":e.actualGasCost.to_string(),
            "actualGasUsed":e.actualGasUsed.to_string(),"entryPoint":log.address,"bundler":from}),
        ));
    }
    let remote = registry.bridges.get(&log.address)?;
    let e = bridge_event(log)?;
    Some((
        "cross-chain",
        json!({"txHash":tx_hash,"logIndex":log.log_index,"bridge":log.address,
        "from":e.from,"to":e.to,"event":e.event,"localToken":e.local_token,"remoteToken":e.remote_token,
        "amount":e.amount.to_string(),"remoteChainId":remote}),
    ))
}

pub(super) fn header_entries(block: &RpcBlock) -> Result<Vec<Entry>> {
    let mut rows = Vec::new();
    ensure!(
        block.withdrawals_root.is_none() || block.withdrawals.is_some(),
        "withdrawals body missing"
    );
    for w in block.withdrawals.iter().flatten() {
        rows.push((
            "withdrawals",
            json!({"index":w.index.to_string(),"validatorIndex":w.validator_index.to_string(),
            "to":w.address,"amountGwei":w.amount.to_string()}),
        ));
    }
    for (i, hash) in block.uncles.iter().enumerate() {
        let header = block.uncle_headers.get(i).and_then(Option::as_ref);
        rows.push(("uncles",json!({"index":i,"hash":hash,"uncleNumber":header.map(|h|h.number.to::<u64>()),
            "miner":header.map(|h|h.miner),"uncleTimestamp":header.map(|h|h.timestamp.to::<u64>())})));
    }
    Ok(rows)
}

fn entries(block: &RpcBlock, receipts: &[Receipt], registry: &Registry) -> Result<Vec<Entry>> {
    let mut rows = header_entries(block)?;
    for (tx, r) in block.transactions.iter().zip(receipts) {
        let hash = tx.hash.to_ascii_lowercase();
        let from = tx.from.to_ascii_lowercase();
        match tx.tx_type.map(|n| n.to::<u64>()) {
            Some(3) => {
                let hashes = tx
                    .blob_versioned_hashes
                    .as_ref()
                    .context("blob transaction missing versioned hashes")?;
                for (i, h) in hashes.iter().enumerate() {
                    rows.push((
                        "blobs",
                        json!({"txHash":hash,"from":from,"to":tx.to,"hash":h,"index":i}),
                    ));
                }
            }
            Some(4) => {
                let auth = tx
                    .authorization_list
                    .as_ref()
                    .context("set-code transaction missing authorization list")?;
                for (i, a) in auth.iter().enumerate() {
                    rows.push(("authorizations",json!({"txHash":hash,"delegate":a.address,"chainId":a.chain_id.to_string(),
                        "nonce":a.nonce.to_string(),"index":i,"authority":a.recover_authority().ok()})));
                }
            }
            _ => {}
        }
        if r.status != Some(false) {
            rows.extend(
                r.logs
                    .iter()
                    .filter_map(|log| log_entry(log, &from, registry)),
            );
        }
    }
    Ok(rows)
}

// Called under the same canonical writer lock as append, fork repair and backfill.
pub async fn save(db: &mut PgConnection, block: &RpcBlock, receipts: &[Receipt]) -> Result<()> {
    let registry = if receipts.iter().any(|r| !r.logs.is_empty()) {
        Registry::load(db).await?
    } else {
        Registry::default()
    };
    let records = entries(block, receipts, &registry)?;
    sqlx::query("DELETE FROM blockchain_entries WHERE block_number=$1")
        .bind(block.number)
        .execute(&mut *db)
        .await?;
    for (batch_index, batch) in records.chunks(256).enumerate() {
        let mut insert = QueryBuilder::<Postgres>::new(
            "INSERT INTO blockchain_entries(kind,block_number,position,data) ",
        );
        insert.push_values(batch.iter().enumerate(), |mut row, (i, (kind, data))| {
            row.push_bind(*kind)
                .push_bind(block.number)
                .push_bind((batch_index * 256 + i) as i64)
                .push_bind(data.to_string())
                .push_unseparated("::jsonb");
        });
        insert.build().execute(&mut *db).await?;
    }
    sqlx::query("UPDATE blocks SET withdrawals_enabled=$2,blobs_enabled=$3 WHERE number=$1")
        .bind(block.number)
        .bind(block.withdrawals.is_some() || block.withdrawals_root.is_some())
        .bind(block.blob_gas_used.is_some())
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM blockchain_backfill_queue WHERE block_number=$1")
        .bind(block.number)
        .execute(db)
        .await?;
    Ok(())
}

async fn backfill_block(
    pool: &PgPool,
    node: &Node,
    height: i64,
    expected_hash: &str,
) -> Result<()> {
    let block = node.block(height).await?;
    ensure!(
        block.hash.eq_ignore_ascii_case(expected_hash),
        "canonical hash changed"
    );
    let receipts = node.receipts(&block).await?;
    let mut db = store::writer(pool).await?;
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM blockchain_backfill_queue q
        JOIN blocks b ON b.number=q.block_number WHERE q.block_number=$1 AND b.hash=$2)",
    )
    .bind(height)
    .bind(expected_hash)
    .fetch_one(&mut *db)
    .await?;
    if pending {
        save(&mut db, &block, &receipts).await?;
    }
    db.commit().await?;
    Ok(())
}

pub async fn backfill(pool: &PgPool, node: &Node) -> Result<bool> {
    const BATCH: i64 = 48;
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT q.block_number,b.hash FROM blockchain_backfill_queue q
        JOIN blocks b ON b.number=q.block_number WHERE q.retry_at <= now()
        ORDER BY q.retry_at,q.block_number DESC LIMIT $1",
    )
    .bind(BATCH)
    .fetch_all(pool)
    .await?;
    let full = rows.len() == BATCH as usize;
    for (height, hash) in rows {
        if let Err(error) = backfill_block(pool, node, height, &hash).await {
            tracing::warn!(height, "protocol backfill deferred: {error:#}");
            sqlx::query(
                "UPDATE blockchain_backfill_queue q SET retry_at=now()+interval '60 seconds'
                FROM blocks b WHERE b.number=q.block_number AND q.block_number=$1 AND b.hash=$2",
            )
            .bind(height)
            .bind(hash)
            .execute(pool)
            .await?;
        }
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::{B256, Bytes};

    fn log<E: SolEvent>(emitter: Address, event: E) -> RpcLog {
        let encoded = event.encode_log_data();
        RpcLog {
            address: emitter,
            topics: encoded.topics().to_vec(),
            data: encoded.data,
            block_number: 1,
            block_hash: B256::ZERO,
            transaction_hash: B256::ZERO,
            transaction_index: 0,
            log_index: 2,
            removed: false,
        }
    }

    #[test]
    fn anonymous_builder_requests_require_exact_layouts_and_emitters() {
        let mut data = vec![1; 184];
        data[80..88].copy_from_slice(&32_000_000_000u64.to_be_bytes());
        let mut l = RpcLog {
            address: BUILDER_DEPOSIT,
            topics: vec![],
            data: data.into(),
            block_number: 1,
            block_hash: B256::ZERO,
            transaction_hash: B256::ZERO,
            transaction_index: 0,
            log_index: 1,
            removed: false,
        };
        let parse = |e: &RpcLog| log_entry(e, "sender", &Registry::default());
        let (name, d) = parse(&l).unwrap();
        assert_eq!(name, "builder-requests");
        assert_eq!(d["amountGwei"], "32000000000");
        l.address = BUILDER_EXIT;
        assert!(parse(&l).is_none());
        l.data = vec![2; 68].into();
        let (_, exit) = parse(&l).unwrap();
        assert_eq!(exit["sourceAddress"], format!("0x{}", "02".repeat(20)));
        assert_eq!(exit["publicKey"], format!("0x{}", "02".repeat(48)));
        l.address = Address::ZERO;
        assert!(parse(&l).is_none());
    }

    #[test]
    fn deposits_require_the_configured_emitter_and_little_endian_fields() {
        let emitter = address!("00000000219ab540356cbb839cbe05303d7705fa");
        let deposit = |amount: &[u8]| {
            log(
                emitter,
                DepositEvent {
                    pubkey: vec![1; 48].into(),
                    withdrawalCredentials: vec![2; 32].into(),
                    amount: Bytes::copy_from_slice(amount),
                    signature: vec![3; 96].into(),
                    index: 2_593_503u64.to_le_bytes().to_vec().into(),
                },
            )
        };
        let amount = 32_000_000_000u64.to_le_bytes();
        let mut registry = Registry::default();
        assert!(log_entry(&deposit(&amount), "", &registry).is_none());
        registry.deposits.insert(emitter);
        assert!(log_entry(&deposit(&amount[..7]), "", &registry).is_none());
        let (kind, row) = log_entry(&deposit(&amount), "", &registry).unwrap();
        assert_eq!(kind, "deposits");
        assert_eq!(row["amountGwei"], "32000000000");
        assert_eq!(row["index"], "2593503");
    }

    #[test]
    fn bridge_event_provenance_and_full_width_amount_are_preserved() {
        let emitter = address!("99c9fc46f92e8a1c0dec1b1747d010903e884be1");
        let event = log(
            emitter,
            ERC20BridgeFinalized {
                localToken: Address::ZERO,
                remoteToken: emitter,
                from: ENTRY_POINTS[0],
                to: ENTRY_POINTS[1],
                amount: U256::MAX,
                extraData: Bytes::new(),
            },
        );
        let mut registry = Registry::default();
        assert!(log_entry(&event, "", &registry).is_none());
        registry.bridges.insert(emitter, 10);
        let (kind, row) = log_entry(&event, "", &registry).unwrap();
        assert_eq!(kind, "cross-chain");
        assert_eq!(row["remoteChainId"], 10);
        assert_eq!(row["event"], "ERC20BridgeFinalized");
        assert_eq!(row["amount"], U256::MAX.to_string());
    }

    #[test]
    fn a_reverted_7702_transaction_still_carries_signed_tuples() {
        let tx = json!({"hash":B256::ZERO,"blockHash":B256::ZERO,"blockNumber":"0x1","transactionIndex":"0x0",
        "from":Address::ZERO,"to":ENTRY_POINTS[1],"value":"0x0","gas":"0x5208","input":"0x","type":"0x4",
        "authorizationList":[{
            "address":"0xd2e28229f6f2c235e57de2ebc727025a1d0530fb","chainId":"0x1","nonce":"0x0",
            "r":"0x20704e01c6c68df24a4817eac7e95bb83c4120b7c627721b2da51a29553c77e1",
            "s":"0x37f19720405181b117d17fd41c3da726575da52d863c0aacf84a6abef1645bd","yParity":"0x0"
        }]});
        let block = serde_json::from_value(json!({"number":"0x1","hash":B256::ZERO,"parentHash":B256::ZERO,
            "timestamp":"0xa","miner":Address::ZERO,"gasUsed":"0x5208","gasLimit":"0x8000","transactions":[tx]})).unwrap();
        let receipt =
            serde_json::from_value(json!({"transactionHash":B256::ZERO,"blockHash":B256::ZERO,
            "transactionIndex":"0x0","gasUsed":"0x5208","status":"0x0","logs":[]}))
            .unwrap();
        let rows = entries(&block, &[receipt], &Registry::default()).unwrap();
        assert_eq!(rows[0].0, "authorizations");
        assert_eq!(
            rows[0].1["authority"],
            "0x34ae34f79768d8bd2b943fb5916eeb03190041b2"
        );
    }
}
