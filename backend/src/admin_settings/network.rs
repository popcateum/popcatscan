use super::*;
use crate::inspector::Inspector;
use std::{sync::Arc, time::Duration};

fn amount(v: &Value) -> Option<i64> {
    let n = i64::from_str_radix(v.as_str()?.strip_prefix("0x")?, 16).ok()?;
    (n >= 0).then_some(n)
}

async fn candidate(cfg: &Config, alias: &str) -> Result<(reqwest::Url, Value)> {
    let url = runtime::endpoints()?
        .remove(alias)
        .context("Unknown RPC candidate.")?;
    let node =
        Inspector::new(&url).map_err(|_| anyhow::anyhow!("Invalid RPC endpoint configuration."))?;
    let (chain, genesis, head) = tokio::join!(
        node.rpc_response("eth_chainId", json!([])),
        node.rpc_response("eth_getBlockByNumber", json!(["0x0", false])),
        node.rpc_response("eth_blockNumber", json!([]))
    );
    let chain = amount(&chain.ok().context("RPC chain identity unavailable.")?["result"])
        .context("RPC chain identity unavailable.")?;
    let block = genesis.ok().context("RPC genesis unavailable.")?;
    let genesis = block["result"]["hash"]
        .as_str()
        .context("RPC genesis unavailable.")?;
    let head = amount(&head.ok().context("RPC block height unavailable.")?["result"])
        .context("RPC block height unavailable.")?;
    let binding:Option<(String,String)>=sqlx::query_as("SELECT id.value,g.value FROM explorer_meta id JOIN explorer_meta g ON g.key='genesis_hash' WHERE id.key='chain_id' AND EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')")
        .fetch_optional(&cfg.db).await?;
    let (stored_id, stored_genesis) =
        binding.context("Index a live network before testing an RPC.")?;
    ensure!(
        chain == cfg.chain_id
            && stored_id == chain.to_string()
            && stored_genesis.eq_ignore_ascii_case(genesis),
        "RPC chain ID or genesis differs from the indexed chain."
    );
    Ok((
        reqwest::Url::parse(&url)
            .ok()
            .context("Invalid configured endpoint.")?,
        json!({"rpc":alias,"chainId":chain,"genesis":genesis,"height":head}),
    ))
}

pub(super) async fn test(cfg: &Config, alias: &str) -> Result<Value> {
    Ok(candidate(cfg, alias).await?.1)
}

pub(super) async fn prepare(cfg: &Config, args: &Value) -> Result<Runtime> {
    fields(args, &["rpc", "confirmations", "pollSeconds", "startBlock"])?;
    let mut desired = runtime::desired(&cfg.db).await?;
    ensure!(
        desired.revision == expected(args)?,
        "Settings changed. Reload before applying changes."
    );
    if let Some(v) = args.get("rpc") {
        desired.rpc = v
            .as_str()
            .context("Select a registered RPC alias.")?
            .to_owned();
    }
    let identity = test(cfg, &desired.rpc).await?;
    for (key, dest, min, max) in [
        ("confirmations", &mut desired.confirmations, 0, 65535),
        ("pollSeconds", &mut desired.poll_seconds, 1, 3600),
        ("startBlock", &mut desired.start_block, 0, i64::MAX),
    ] {
        if let Some(v) = args.get(key) {
            *dest = if v.is_null() {
                None
            } else {
                Some(
                    v.as_i64()
                        .filter(|n| (min..=max).contains(n))
                        .context("Invalid numeric indexer setting.")?,
                )
            };
        }
    }
    if let Some(n) = desired.start_block {
        ensure!(
            n <= identity["height"].as_i64().unwrap_or(-1),
            "Historical start exceeds the current RPC height."
        );
    }
    Ok(desired)
}

pub(super) async fn update(tx: &mut Transaction<'_, Postgres>, desired: Runtime) -> Result<Value> {
    let revision:i64=sqlx::query_scalar("UPDATE admin_runtime SET revision=revision+1,rpc=$2,confirmations=$3,poll_seconds=$4,start_block=$5
        WHERE id=1 AND revision=$1 RETURNING revision").bind(desired.revision).bind(desired.rpc).bind(desired.confirmations)
        .bind(desired.poll_seconds).bind(desired.start_block).fetch_optional(&mut **tx).await?.context("Settings changed. Reload before applying changes.")?;
    Ok(json!({"revision":revision}))
}

pub(super) async fn status(cfg: &Config) -> Result<Value> {
    let settings = runtime::desired(&cfg.db).await?;
    let services:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('service',service,'revision',revision,'rpc',rpc,'confirmations',confirmations,'pollSeconds',poll_seconds,'startBlock',start_block,'appliedAt',applied_at,'lastSeen',seen_at,'error',error,'online',seen_at>now()-interval '1 minute') FROM admin_runtime_status ORDER BY service").fetch_all(&cfg.db).await?;
    let indexed:Value=sqlx::query_scalar("SELECT jsonb_build_object('height',(SELECT max(number) FROM blocks),'first',(SELECT min(number) FROM blocks),'genesis',(SELECT value FROM explorer_meta WHERE key='genesis_hash'),'mode',(SELECT value FROM explorer_meta WHERE key='data_mode'),'remaining', CASE WHEN bound IS NOT NULL THEN greatest(0,bound-coalesce((SELECT max(number)+1 FROM blocks WHERE number>=low AND number<bound),low)) ELSE 0 END)
        FROM (SELECT (SELECT value::bigint FROM explorer_meta WHERE key='history_until') bound,(SELECT value::bigint FROM explorer_meta WHERE key='history_from') low) q").fetch_one(&cfg.db).await?;
    let rpc_height = if let Some(node) = cfg.inspector.as_ref() {
        node.rpc_response("eth_blockNumber", json!([]))
            .await
            .ok()
            .and_then(|v| amount(&v["result"]))
    } else {
        None
    };
    Ok(
        json!({"desired":settings,"services":services,"indexed":indexed,"chainId":cfg.chain_id,"rpcHeight":rpc_height,
        "lag":rpc_height.zip(indexed["height"].as_i64()).map(|(h,i)|h-i)}),
    )
}

pub(super) fn start(cfg: &Config) {
    let Some(node) = cfg.inspector.as_ref().map(Arc::clone) else {
        return;
    };
    let cfg = cfg.clone();
    tokio::spawn(async move {
        let mut active = Runtime {
            revision: 0,
            rpc: "default".into(),
            confirmations: None,
            poll_seconds: None,
            start_block: None,
        };
        loop {
            let mut error = None;
            if let Ok(desired) = runtime::desired(&cfg.db).await
                && desired.revision != active.revision
            {
                if let Ok((url, _)) = candidate(&cfg, &desired.rpc).await {
                    node.set_endpoint(url.clone()).await;
                    crate::blockchain_live::set_endpoint(url).await;
                    active = desired;
                    active.confirmations = None;
                    active.poll_seconds = None;
                    active.start_block = None;
                } else {
                    error =
                        Some("The desired endpoint could not be verified against this database.");
                }
            }
            let _ = runtime::acknowledge(&cfg.db, "api", &active, error).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });
}
