use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use alloy_primitives::{Bytes, U256};
use reqwest::{Client, Url};
use serde_json::{Value, json};
use tokio::sync::{Mutex, Semaphore};

use crate::api::{ApiError, Result};

#[derive(Clone)]
pub struct Metadata {
    pub standard: &'static str,
    pub name: Option<String>,
    pub symbol: Option<String>,
    pub decimals: Option<i16>,
    pub supply: Option<String>,
}

#[derive(Default)]
pub struct WalletState {
    pub balance_wei: Option<String>,
    pub nonce: Option<String>,
    pub account_type: Option<&'static str>,
}

struct CacheEntry {
    until: Instant,
    metadata: Option<Metadata>,
}

pub struct Inspector {
    endpoint: std::sync::RwLock<Url>,
    client: Client,
    slots: Semaphore,
    cache: Mutex<HashMap<(i64, String), CacheEntry>>,
}

impl Inspector {
    pub fn new(url: &str) -> anyhow::Result<Arc<Self>> {
        let endpoint = Url::parse(url).map_err(|_| anyhow::anyhow!("invalid RPC_URL"))?;
        anyhow::ensure!(
            matches!(endpoint.scheme(), "https" | "http"),
            "RPC_URL must use HTTP or HTTPS"
        );
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(4))
            .build()?;
        Ok(Arc::new(Self {
            endpoint: std::sync::RwLock::new(endpoint),
            client,
            slots: Semaphore::new(4),
            cache: Mutex::new(HashMap::new()),
        }))
    }

    pub async fn set_endpoint(&self, url: Url) {
        *self.endpoint.write().expect("RPC endpoint lock") = url;
        self.cache.lock().await.clear();
    }

    pub async fn inspect(&self, chain_id: i64, address: &str) -> Result<Metadata> {
        let key = (chain_id, address.to_owned());
        if let Some(entry) = self.cache.lock().await.get(&key)
            && entry.until > Instant::now()
        {
            return entry.metadata.clone().ok_or(ApiError::Missing);
        }
        let _permit = self
            .slots
            .try_acquire()
            .map_err(|_| ApiError::RpcUnavailable)?;
        let metadata = tokio::time::timeout(Duration::from_secs(5), self.read(chain_id, address))
            .await
            .map_err(|_| ApiError::RpcUnavailable)??;
        let mut cache = self.cache.lock().await;
        let now = Instant::now();
        cache.retain(|_, entry| entry.until > now);
        if cache.len() >= 256
            && let Some(oldest) = cache
                .iter()
                .min_by_key(|(_, v)| v.until)
                .map(|(k, _)| k.clone())
        {
            cache.remove(&oldest);
        }
        let ttl = if metadata.is_some() { 120 } else { 30 };
        cache.insert(
            key,
            CacheEntry {
                until: now + Duration::from_secs(ttl),
                metadata: metadata.clone(),
            },
        );
        metadata.ok_or(ApiError::Missing)
    }

    pub(crate) async fn rpc_response(&self, method: &str, params: Value) -> Result<Value> {
        let endpoint = self.endpoint.read().expect("RPC endpoint lock").clone();
        let mut response = self
            .client
            .post(endpoint)
            .json(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| ApiError::RpcUnavailable)?;
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| ApiError::RpcUnavailable)?
        {
            if body.len().saturating_add(chunk.len()) > 256 * 1024 {
                return Err(ApiError::RpcUnavailable);
            }
            body.extend_from_slice(&chunk);
        }
        let reply: Value = serde_json::from_slice(&body).map_err(|_| ApiError::RpcUnavailable)?;
        if reply.get("id").and_then(Value::as_u64) != Some(1) {
            return Err(ApiError::RpcUnavailable);
        }
        Ok(reply)
    }

    async fn rpc(&self, method: &str, params: Value) -> Result<Option<String>> {
        let reply = self.rpc_response(method, params).await?;
        if let Some(error) = reply.get("error") {
            let msg = error["message"].as_str().unwrap_or("").to_ascii_lowercase();
            // Optional selectors routinely revert. RPC outages, limits and unavailable historical state are infrastructure errors.
            if method == "eth_call"
                && (error["code"].as_i64() == Some(3)
                    || [
                        "revert",
                        "invalid opcode",
                        "out of gas",
                        "invalid jump destination",
                    ]
                    .iter()
                    .any(|word| msg.contains(word)))
            {
                return Ok(None);
            }
            return Err(ApiError::RpcUnavailable);
        }
        reply["result"]
            .as_str()
            .map(|s| Some(s.to_owned()))
            .ok_or(ApiError::RpcUnavailable)
    }

    async fn quantity(&self, method: &str) -> Result<i64> {
        let raw = self
            .rpc(method, json!([]))
            .await?
            .ok_or(ApiError::RpcUnavailable)?;
        raw.strip_prefix("0x")
            .and_then(|s| i64::from_str_radix(s, 16).ok())
            .filter(|n| *n >= 0)
            .ok_or(ApiError::RpcUnavailable)
    }

    pub async fn wallet_state(
        &self,
        chain_id: i64,
        address: &str,
        block_hash: &str,
    ) -> WalletState {
        let read = async {
            let _slot = self.slots.acquire().await.ok()?;
            if self.quantity("eth_chainId").await.ok()? != chain_id {
                return None;
            }
            // Bind all three reads to the indexed canonical hash, including across a reorg.
            let params = json!([address, {"blockHash":block_hash,"requireCanonical":true}]);
            let (balance, nonce, code) = tokio::join!(
                self.rpc("eth_getBalance", params.clone()),
                self.rpc("eth_getTransactionCount", params.clone()),
                self.rpc("eth_getCode", params)
            );
            let decimal = |reply: Result<Option<String>>| {
                let raw = reply.ok()??;
                let hex = raw.strip_prefix("0x")?;
                if hex.is_empty() || hex.len() > 64 {
                    return None;
                }
                U256::from_str_radix(hex, 16).ok().map(|v| v.to_string())
            };
            let account_type = code.ok().flatten().and_then(|raw| {
                raw.strip_prefix("0x")?;
                let code = raw.parse::<Bytes>().ok()?;
                Some(if code.is_empty() {
                    "address"
                } else if code.len() == 23 && code.starts_with(&[0xef, 0x01, 0x00]) {
                    "delegated"
                } else {
                    "contract"
                })
            });
            Some(WalletState {
                balance_wei: decimal(balance),
                nonce: decimal(nonce),
                account_type,
            })
        };
        tokio::time::timeout(Duration::from_secs(3), read)
            .await
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    pub(crate) async fn nft_token_uri(
        &self,
        chain_id: i64,
        address: &str,
        id: U256,
        standard: &str,
        block_hash: &str,
    ) -> Result<Option<String>> {
        use alloy_sol_types::{SolType, sol_data};
        let _permit = self
            .slots
            .try_acquire()
            .map_err(|_| ApiError::RpcUnavailable)?;
        if self.quantity("eth_chainId").await? != chain_id {
            return Err(ApiError::RpcUnavailable);
        }
        let multi = standard == "ERC-1155";
        let selector = if multi { "0x0e89341c" } else { "0xc87b56dd" };
        let hex_id = format!("{id:064x}");
        let raw = self
            .rpc(
                "eth_call",
                json!([
                    {"to":address,"data":format!("{selector}{hex_id}"),"gas":"0xf4240"},
                    {"blockHash":block_hash,"requireCanonical":true}
                ]),
            )
            .await?;
        Ok(raw
            .and_then(|s| s.parse::<Bytes>().ok())
            .and_then(|data| sol_data::String::abi_decode_validate(&data).ok())
            .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
            .map(|s| if multi { s.replace("{id}", &hex_id) } else { s }))
    }

    async fn call(&self, address: &str, selector: &str, height: &str) -> Result<Option<Bytes>> {
        let data = self
            .rpc(
                "eth_call",
                json!([{"to":address,"data":selector,"gas":"0x186a0"},height]),
            )
            .await?;
        data.map(|s| s.parse::<Bytes>().map_err(|_| ApiError::RpcUnavailable))
            .transpose()
    }

    async fn supports(&self, address: &str, interface: &str, height: &str) -> Result<Option<bool>> {
        let selector = format!("0x01ffc9a7{interface:0<64}");
        let data = self.call(address, &selector, height).await?;
        Ok(word(data.as_ref()).and_then(|n| {
            if n == U256::ZERO {
                Some(false)
            } else if n == U256::from(1) {
                Some(true)
            } else {
                None
            }
        }))
    }

    async fn read(&self, chain_id: i64, address: &str) -> Result<Option<Metadata>> {
        let (actual, number) = tokio::try_join!(
            self.quantity("eth_chainId"),
            self.quantity("eth_blockNumber")
        )?;
        if actual != chain_id {
            return Err(ApiError::RpcUnavailable);
        }
        let height = format!("0x{number:x}");
        let code = self
            .rpc("eth_getCode", json!([address, height]))
            .await?
            .ok_or(ApiError::RpcUnavailable)?;
        let code = code
            .parse::<Bytes>()
            .map_err(|_| ApiError::RpcUnavailable)?;
        if code.is_empty() {
            return Ok(None);
        }
        let (supports_165, invalid_id) = tokio::try_join!(
            self.supports(address, "01ffc9a7", &height),
            self.supports(address, "ffffffff", &height),
        )?;
        let nft = if supports_165 == Some(true) && invalid_id == Some(false) {
            let (multi, single) = tokio::try_join!(
                self.supports(address, "d9b67a26", &height),
                self.supports(address, "80ac58cd", &height),
            )?;
            if multi == Some(true) {
                Some("ERC-1155")
            } else if single == Some(true) {
                Some("ERC-721")
            } else {
                None
            }
        } else {
            None
        };
        let (name, symbol, supply) = tokio::try_join!(
            self.call(address, "0x06fdde03", &height),
            self.call(address, "0x95d89b41", &height),
            self.call(address, "0x18160ddd", &height),
        )?;
        let name = name.as_ref().and_then(|b| popcatscan::decode_label(b));
        let symbol = symbol.as_ref().and_then(|b| popcatscan::decode_label(b));
        let supply = word(supply.as_ref()).map(|v| v.to_string());
        let (standard, decimals) = if let Some(standard) = nft {
            (standard, None)
        } else {
            let balance_of = format!("0x70a08231{:0>64}", &address[2..]);
            let (decimals, balance) = tokio::try_join!(
                self.call(address, "0x313ce567", &height),
                self.call(address, &balance_of, &height),
            )?;
            let decimals = word(decimals.as_ref())
                .and_then(|n| u8::try_from(n).ok())
                .map(i16::from);
            if (name.is_none() && symbol.is_none())
                || supply.is_none()
                || decimals.is_none()
                || word(balance.as_ref()).is_none()
            {
                return Ok(None);
            }
            ("ERC-20", decimals)
        };
        Ok(Some(Metadata {
            standard,
            name,
            symbol,
            decimals,
            supply,
        }))
    }
}

fn word(data: Option<&Bytes>) -> Option<U256> {
    data.filter(|b| b.len() == 32)
        .map(|b| U256::from_be_slice(b))
}
