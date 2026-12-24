#[path = "history_rpc.rs"]
mod history;

use std::{
    fmt,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use futures_util::{StreamExt, TryStreamExt, stream};
use num_bigint::BigUint;
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::{Value, json};

fn hex_digits(raw: &str) -> Result<&str> {
    let digits = raw.strip_prefix("0x").context("expected a hex quantity")?;
    ensure!(
        !digits.is_empty() && digits.len() <= 64 && digits.bytes().all(|c| c.is_ascii_hexdigit()),
        "invalid uint256 hex quantity"
    );
    Ok(digits)
}

fn number(raw: &str) -> Result<i64> {
    Ok(i64::from_str_radix(hex_digits(raw)?, 16)?)
}

pub(super) fn quantity<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    number(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

fn decimal(raw: &str) -> Result<String> {
    Ok(BigUint::parse_bytes(hex_digits(raw)?.as_bytes(), 16)
        .context("invalid hex digits")?
        .to_string())
}

fn wei<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    decimal(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

fn optional_wei<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d)?
        .as_deref()
        .map(decimal)
        .transpose()
        .map_err(serde::de::Error::custom)
}

fn receipt_status<'de, D: Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    Option::<String>::deserialize(d)?
        .as_deref()
        .map(|value| match number(value) {
            Ok(0) => Ok(false),
            Ok(1) => Ok(true),
            _ => Err(serde::de::Error::custom("invalid receipt status")),
        })
        .transpose()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcBlock {
    #[serde(deserialize_with = "quantity")]
    pub number: i64,
    pub hash: String,
    pub parent_hash: String,
    #[serde(deserialize_with = "quantity")]
    pub timestamp: i64,
    pub miner: String,
    #[serde(deserialize_with = "quantity")]
    pub gas_used: i64,
    #[serde(deserialize_with = "quantity")]
    pub gas_limit: i64,
    #[serde(default, deserialize_with = "optional_wei")]
    pub base_fee_per_gas: Option<String>,
    pub transactions: Vec<RpcTransaction>,
    #[serde(default)]
    pub uncles: Vec<alloy_primitives::B256>,
    #[serde(skip)]
    pub uncle_headers: Vec<Option<Uncle>>,
    pub withdrawals: Option<Vec<Withdrawal>>,
    pub withdrawals_root: Option<alloy_primitives::B256>,
    pub slot_number: Option<alloy_primitives::U64>,
    pub block_access_list_hash: Option<alloy_primitives::B256>,
    pub blob_gas_used: Option<alloy_primitives::U64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Uncle {
    pub hash: alloy_primitives::B256,
    pub number: alloy_primitives::U64,
    pub miner: alloy_primitives::Address,
    pub timestamp: alloy_primitives::U64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Withdrawal {
    pub index: alloy_primitives::U64,
    pub validator_index: alloy_primitives::U64,
    pub address: alloy_primitives::Address,
    pub amount: alloy_primitives::U64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcTransaction {
    pub hash: String,
    pub block_hash: String,
    #[serde(deserialize_with = "quantity")]
    pub block_number: i64,
    #[serde(deserialize_with = "quantity")]
    pub transaction_index: i64,
    pub from: String,
    pub to: Option<String>,
    #[serde(deserialize_with = "wei")]
    pub value: String,
    #[serde(default, deserialize_with = "optional_wei")]
    pub gas_price: Option<String>,
    #[serde(deserialize_with = "quantity")]
    pub gas: i64,
    pub input: String,
    #[serde(rename = "type", default)]
    pub tx_type: Option<alloy_primitives::U64>,
    pub blob_versioned_hashes: Option<Vec<alloy_primitives::B256>>,
    pub authorization_list: Option<Vec<alloy_eip7702::SignedAuthorization>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    pub contract_address: Option<alloy_primitives::Address>,
    pub logs: Vec<crate::events::RpcLog>,
    block_hash: String,
    pub transaction_hash: String,
    #[serde(deserialize_with = "quantity")]
    transaction_index: i64,
    #[serde(default, deserialize_with = "receipt_status")]
    pub status: Option<bool>,
    #[serde(deserialize_with = "quantity")]
    pub gas_used: i64,
    #[serde(default, deserialize_with = "optional_wei")]
    pub effective_gas_price: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    slot_number: Option<alloy_primitives::U64>,
    block_access_list_hash: Option<alloy_primitives::B256>,
    #[serde(deserialize_with = "quantity")]
    number: i64,
    hash: String,
}

#[derive(Deserialize, Debug)]
struct RpcError {
    code: i64,
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JSON-RPC error {}", self.code)
    }
}
impl std::error::Error for RpcError {}

#[derive(Deserialize)]
struct Reply<T> {
    result: Option<T>,
    error: Option<RpcError>,
}

pub struct Node {
    url: reqwest::Url,
    client: reqwest::Client,
    use_block_receipts: AtomicBool,
}

impl Node {
    pub fn new(url: &str) -> Result<Self> {
        let url = reqwest::Url::parse(url).context("invalid RPC_URL")?;
        ensure!(
            matches!(url.scheme(), "http" | "https"),
            "RPC_URL must be an HTTP(S) endpoint"
        );
        Ok(Self {
            url,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()?,
            use_block_receipts: AtomicBool::new(true),
        })
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T> {
        let request = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
        let response = self
            .client
            .post(self.url.clone())
            .json(&request)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(reqwest::Error::without_url)
            .with_context(|| method.to_owned())?;
        let reply = response
            .json::<Reply<T>>()
            .await
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("decode {method} reply"))?;
        if let Some(error) = reply.error {
            return Err(error).with_context(|| method.to_owned());
        }
        reply
            .result
            .with_context(|| format!("{method} returned null"))
    }

    pub async fn contract_call(
        &self,
        address: &str,
        selector: &str,
        height: i64,
    ) -> Result<alloy_primitives::Bytes> {
        self.call(
            "eth_call",
            json!([{"to":address, "data":selector, "gas":"0x186a0"}, format!("0x{height:x}")]),
        )
        .await
    }

    pub async fn chain_id(&self) -> Result<i64> {
        number(&self.call::<String>("eth_chainId", json!([])).await?)
    }

    pub async fn height(&self) -> Result<i64> {
        number(&self.call::<String>("eth_blockNumber", json!([])).await?)
    }

    pub async fn hash(&self, height: i64) -> Result<String> {
        Ok(self.header(height).await?.hash.to_ascii_lowercase())
    }

    pub async fn amsterdam_fields(&self, height: i64, hash: &str) -> Result<(i64, String)> {
        let header = self.header(height).await?;
        ensure!(
            header.hash.eq_ignore_ascii_case(hash),
            "header hash changed"
        );
        let slot = header.slot_number.context("missing slot number")?;
        let root = header
            .block_access_list_hash
            .context("missing block access list hash")?;
        Ok((i64::try_from(slot)?, root.to_string()))
    }

    async fn header(&self, height: i64) -> Result<Header> {
        let header: Header = self
            .call(
                "eth_getBlockByNumber",
                json!([format!("0x{height:x}"), false]),
            )
            .await?;
        ensure!(
            header.number == height,
            "node returned the wrong header height"
        );
        Ok(header)
    }

    pub(super) async fn observed_header(
        &self,
        number: i64,
    ) -> Result<crate::head_watch::ObservedHeader> {
        self.call(
            "eth_getBlockByNumber",
            json!([format!("0x{number:x}"), false]),
        )
        .await
    }

    pub async fn block(&self, height: i64) -> Result<RpcBlock> {
        let block: RpcBlock = self
            .call(
                "eth_getBlockByNumber",
                json!([format!("0x{height:x}"), true]),
            )
            .await?;
        self.complete_block(height, block).await
    }

    async fn complete_block(&self, height: i64, mut block: RpcBlock) -> Result<RpcBlock> {
        ensure!(
            block.number == height,
            "node returned the wrong block height"
        );
        for (index, tx) in block.transactions.iter().enumerate() {
            ensure!(
                tx.block_number == height
                    && tx.transaction_index == index as i64
                    && tx.block_hash.eq_ignore_ascii_case(&block.hash),
                "transaction belongs to a different block or position"
            );
        }
        for (index, expected) in block.uncles.iter().enumerate() {
            let header = match self
                .call::<Uncle>(
                    "eth_getUncleByBlockHashAndIndex",
                    json!([block.hash, format!("0x{index:x}")]),
                )
                .await
            {
                Ok(uncle) => {
                    ensure!(uncle.hash == *expected, "RPC returned an unrelated uncle");
                    Some(uncle)
                }
                Err(error)
                    if error
                        .downcast_ref::<RpcError>()
                        .is_some_and(|e| matches!(e.code, -32601 | -32004)) =>
                {
                    None
                }
                Err(error) => return Err(error),
            };
            block.uncle_headers.push(header);
        }
        Ok(block)
    }

    async fn fetch_receipts(&self, block: &RpcBlock) -> Result<Vec<Receipt>> {
        if block.transactions.is_empty() {
            return Ok(Vec::new());
        }
        if self.use_block_receipts.load(Ordering::Relaxed) {
            match self
                .call(
                    "eth_getBlockReceipts",
                    json!([format!("0x{:x}", block.number)]),
                )
                .await
            {
                Ok(receipts) => return Ok(receipts),
                Err(error) => {
                    let code = error.downcast_ref::<RpcError>().map(|e| e.code);
                    if !matches!(code, Some(-32601 | -32602 | -32004 | -32001)) {
                        return Err(error);
                    }
                    self.use_block_receipts.store(false, Ordering::Relaxed);
                }
            }
        }
        stream::iter(
            block
                .transactions
                .iter()
                .map(|tx| self.call("eth_getTransactionReceipt", json!([tx.hash]))),
        )
        .buffered(6)
        .try_collect()
        .await
    }

    pub async fn receipts(&self, block: &RpcBlock) -> Result<Vec<Receipt>> {
        block.check_receipts(self.fetch_receipts(block).await?)
    }
}

impl RpcBlock {
    fn check_receipts(&self, mut receipts: Vec<Receipt>) -> Result<Vec<Receipt>> {
        ensure!(
            receipts.len() == self.transactions.len(),
            "incomplete set of transaction receipts"
        );
        receipts.sort_unstable_by_key(|r| r.transaction_index);
        let mut previous_log = None;
        for (tx, receipt) in self.transactions.iter().zip(&receipts) {
            if receipt.transaction_index != tx.transaction_index
                || !receipt.transaction_hash.eq_ignore_ascii_case(&tx.hash)
                || !receipt.block_hash.eq_ignore_ascii_case(&self.hash)
            {
                bail!("receipt belongs to a different transaction or block")
            }
            if !receipt.logs.is_empty() {
                let canonical_block = self.hash.parse::<alloy_primitives::B256>()?;
                let canonical_tx = tx.hash.parse::<alloy_primitives::B256>()?;
                for log in &receipt.logs {
                    ensure!(
                        !log.removed
                            && log.block_hash == canonical_block
                            && log.block_number == self.number
                            && log.transaction_hash == canonical_tx
                            && log.transaction_index == tx.transaction_index
                            && previous_log.is_none_or(|index| index < log.log_index),
                        "receipt contains an orphan, misplaced or unordered log"
                    );
                    previous_log = Some(log.log_index);
                }
            }
        }
        Ok(receipts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_full_width_uint256_to_exact_decimal_wei() {
        let maximum = format!("0x{}", "f".repeat(64));
        assert_eq!(
            decimal(&maximum).unwrap(),
            "115792089237316195423570985008687907853269984665640564039457584007913129639935"
        );
        assert_eq!(decimal("0x0").unwrap(), "0");
        assert!(decimal(&format!("0x1{}", "0".repeat(64))).is_err());
    }

    #[test]
    fn accepts_complete_receipts_from_the_expected_branch_only() {
        let block_hash = format!("0x{:064x}", 42);
        let tx_hash = format!("0x{:064x}", 909);
        let sender = format!("0x{:040x}", 1);
        let block: RpcBlock = serde_json::from_value(json!({
            "number": "0x2", "hash": block_hash, "parentHash": format!("0x{:064x}", 41),
            "timestamp": "0xc", "miner": sender, "gasUsed": "0x5208", "gasLimit": "0x8000",
            "transactions": [{
                "hash": tx_hash, "blockHash": block_hash, "blockNumber": "0x2", "transactionIndex": "0x0",
                "from": sender, "to": null, "value": "0x0", "gas": "0x5208", "input": "0x"
            }]
        })).unwrap();
        let receipt = |hash: &str| {
            serde_json::from_value::<Receipt>(json!({
                "blockHash": hash, "transactionHash": tx_hash, "transactionIndex": "0x0",
                "gasUsed": "0x5208", "status": "0x1", "logs": []
            }))
            .unwrap()
        };

        assert!(block.check_receipts(Vec::new()).is_err());
        let other_branch = format!("0x{:064x}", 43);
        assert!(block.check_receipts(vec![receipt(&other_branch)]).is_err());
        assert!(block.check_receipts(vec![receipt(&block_hash)]).is_ok());
    }
}
