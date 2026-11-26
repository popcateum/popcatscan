use super::*;
use std::time::Duration;

pub fn start(cfg: &Config) {
    if cfg.inspector.is_none() {
        return;
    }
    let cfg = cfg.clone();
    tokio::spawn(async move {
        loop {
            if let Err(ApiError::Database(e)) = observe(&cfg).await {
                tracing::warn!(%e,"could not save explorer node sample");
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

async fn observe(cfg: &Config) -> Result<()> {
    let Some((height, hash, genesis)) = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT number,hash,(SELECT value FROM explorer_meta WHERE key='genesis_hash') FROM blocks
         WHERE EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
         AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$1)
         ORDER BY number DESC LIMIT 1",
    )
    .bind(cfg.chain_id.to_string())
    .fetch_optional(&cfg.db)
    .await?
    else {
        return Ok(());
    };
    let tag = format!("0x{height:x}");
    let (chain, zero, block) = tokio::join!(
        rpc(cfg, "eth_chainId", json!([])),
        rpc(cfg, "eth_getBlockByNumber", json!(["0x0", false])),
        rpc(cfg, "eth_getBlockByNumber", json!([tag, false]))
    );
    if chain.as_ref().and_then(quantity) != Some(cfg.chain_id as u64)
        || zero.as_ref().and_then(|b| b["hash"].as_str()) != Some(&genesis)
        || block.as_ref().and_then(|b| b["hash"].as_str()) != Some(&hash)
    {
        return Ok(());
    }
    let (client, peers, pool, fee, suggested) = tokio::join!(
        rpc(cfg, "web3_clientVersion", json!([])),
        rpc(cfg, "net_peerCount", json!([])),
        rpc(cfg, "txpool_status", json!([])),
        rpc(cfg, "eth_feeHistory", json!(["0x14", tag, [10, 50, 90]])),
        rpc(cfg, "eth_gasPrice", json!([]))
    );
    let oracle = fee.as_ref().and_then(quotes);
    let source = if oracle.is_some() {
        "feeHistory"
    } else {
        "gasPrice"
    };
    let values = oracle.or_else(|| suggested.as_ref().and_then(quantity).map(|n| [n; 3]));
    let client = client
        .as_ref()
        .and_then(Value::as_str)
        .map(|s| s.chars().take(160).collect::<String>());
    let peers = peers
        .as_ref()
        .and_then(quantity)
        .and_then(|n| i64::try_from(n).ok());
    let pending = pool
        .as_ref()
        .and_then(|p| quantity(&p["pending"]))
        .and_then(|n| i64::try_from(n).ok());
    let mut db = cfg.db.begin().await?;
    sqlx::query("INSERT INTO explorer_node_samples(chain_id,genesis,observed,block_number,client,peers,pending,quotes,source)
         VALUES($1,$2,(extract(epoch from now())::bigint/60)*60,$3,$4,$5,$6,$7,$8) ON CONFLICT DO NOTHING")
        .bind(cfg.chain_id).bind(&genesis).bind(height).bind(client).bind(peers).bind(pending)
        .bind(json!(values.map(|a|a.map(|n|n.to_string())))).bind(source).execute(&mut *db).await?;
    sqlx::query("DELETE FROM explorer_node_samples WHERE chain_id=$1 AND genesis=$2 AND observed<extract(epoch from now())::bigint-2678400")
        .bind(cfg.chain_id).bind(genesis).execute(&mut *db).await?;
    db.commit().await?;
    Ok(())
}

// Empty blocks have no observed tips. Use the median of each included-block
// priority-fee percentile, plus the next base fee reported by the same query.
fn quotes(fee: &Value) -> Option<[u64; 3]> {
    let base = quantity(fee["baseFeePerGas"].as_array()?.last()?)?;
    let mut columns: [Vec<u64>; 3] = Default::default();
    for (block, ratio) in fee["reward"]
        .as_array()?
        .iter()
        .zip(fee["gasUsedRatio"].as_array()?)
    {
        if ratio.as_f64()? <= 0. {
            continue;
        }
        for (i, column) in columns.iter_mut().enumerate() {
            column.push(quantity(&block[i])?);
        }
    }
    let mut result = [0; 3];
    for (i, column) in columns.iter_mut().enumerate() {
        column.sort_unstable();
        result[i] = base.checked_add(*column.get(column.len() / 2)?)?;
    }
    Some(result)
}

const SAMPLE_SCOPE: &str = " FROM explorer_node_samples WHERE chain_id=$1 AND genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash') AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')";
async fn recent_sample(cfg: &Config) -> Result<Option<Value>> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('time',observed,'height',block_number,'client',client,
        'peers',peers,'pending',pending,'quotes',quotes,'source',source) {SAMPLE_SCOPE}
        AND observed >= extract(epoch from now())::bigint-180 ORDER BY observed DESC LIMIT 1"
    ))
    .bind(cfg.chain_id)
    .fetch_optional(&cfg.db)
    .await?)
}
#[derive(Deserialize)]
pub(super) struct NodeOptions {
    days: Option<i64>,
}
pub(super) async fn nodes(
    State(cfg): State<Config>,
    Query(opt): Query<NodeOptions>,
) -> Result<Json<Value>> {
    let days = opt.days.unwrap_or(1);
    if ![1, 7, 30].contains(&days) {
        return Err(ApiError::BadRequest("Choose 1, 7 or 30 days."));
    }
    let bucket = if days == 1 { 3600 } else { 86400 };
    let rows: Vec<Value>=sqlx::query_scalar(&format!("SELECT jsonb_build_object('time',(observed/$3)*$3,'peers',round(avg(peers)::numeric,2),'samples',count(*)) {SAMPLE_SCOPE}
        AND observed>=extract(epoch from now())::bigint-$2 AND peers IS NOT NULL GROUP BY (observed/$3) ORDER BY (observed/$3)"))
        .bind(cfg.chain_id).bind(days*86400).bind(bucket as i64).fetch_all(&cfg.db).await?;
    Ok(Json(
        json!({"node":recent_sample(&cfg).await?,"history":rows,"days":days}),
    ))
}

pub(super) async fn gas(State(cfg): State<Config>) -> Result<Json<Value>> {
    let mut db = snapshot(&cfg.db).await?;
    let summary: Value=sqlx::query_scalar("SELECT jsonb_build_object('block',max(number),'time',max(timestamp),'txPerBlock',round(avg(transaction_count),1),
        'utilization',round(100.0*sum(gas_used)/nullif(sum(gas_limit),0),2),'base', (array_agg(base_fee_per_gas::text ORDER BY number DESC))[1])
        FROM (SELECT * FROM blocks ORDER BY number DESC LIMIT 5) recent").fetch_one(&mut *db).await?;
    let tip_time = summary["time"].as_i64().unwrap_or(0);
    let floor: Option<i64> = sqlx::query_scalar(
        "SELECT number FROM blocks WHERE timestamp>=$1 ORDER BY timestamp LIMIT 1",
    )
    .bind(tip_time - 7 * 86400)
    .fetch_optional(&mut *db)
    .await?;
    let from = floor.unwrap_or(0);
    let heat: Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('time',(b.timestamp/3600)*3600,'wei',round(avg(t.gas_price))::text,'count',count(*))
        FROM transactions t JOIN blocks b ON b.number=t.block_number WHERE t.block_number>=$1 AND b.timestamp>=$2 AND t.gas_price IS NOT NULL GROUP BY b.timestamp/3600 ORDER BY b.timestamp/3600")
        .bind(from).bind(tip_time-7*86400).fetch_all(&mut *db).await?;
    let mut ranks = Vec::new();
    for addr in ["to_address", "from_address"] {
        let sql=format!("WITH fees AS (SELECT {addr} AS a, sum(t.gas_used*gas_price) AS fee,
             coalesce(sum(t.gas_used*gas_price) FILTER(WHERE b.timestamp>=$3),0) AS recent
             FROM transactions t JOIN blocks b ON b.number=t.block_number
             WHERE t.block_number>=$1 AND b.timestamp>=$2 AND gas_price IS NOT NULL AND t.gas_used IS NOT NULL GROUP BY {addr}),
             ranked AS (SELECT *,sum(fee) OVER () AS total,sum(recent) OVER () AS total3 FROM fees)
             SELECT jsonb_build_object('address',a,'fee',fee::text,'recent',recent::text,'share3',round(100.0*recent/nullif(total3,0),2),'share',round(100.0*fee/nullif(total,0),2))
             FROM ranked WHERE a IS NOT NULL ORDER BY fee DESC,a LIMIT 50");
        let rows: Vec<Value> = sqlx::query_scalar(&sql)
            .bind(from)
            .bind(tip_time - 86400)
            .bind(tip_time - 10800)
            .fetch_all(&mut *db)
            .await?;
        ranks.push(rows);
    }
    let prices: Vec<Value>=sqlx::query_scalar("WITH latest AS (SELECT number,timestamp FROM blocks WHERE transaction_count>0 ORDER BY number DESC LIMIT 20)
        SELECT jsonb_build_object('block',b.number,'time',b.timestamp,'low',min(t.gas_price)::text,'average',round(avg(t.gas_price))::text,'high',max(t.gas_price)::text)
        FROM latest b JOIN transactions t ON t.block_number=b.number WHERE t.gas_price IS NOT NULL GROUP BY b.number,b.timestamp ORDER BY b.number DESC").fetch_all(&mut *db).await?;
    // Bound the estimate to a concrete sample of successful, mined transactions.
    let actions: Vec<Value> = sqlx::query_scalar("WITH recent AS MATERIALIZED (
        SELECT hash,to_address,gas_used,left(input,10) AS method FROM transactions
        WHERE status AND gas_used>0 ORDER BY block_number DESC,transaction_index DESC LIMIT 1000
    ), categorized AS (
        SELECT CASE
           WHEN r.to_address IS NULL THEN 'Contract deployment'
           WHEN r.method='0x' AND r.gas_used=21000 THEN 'Native transfer'
           WHEN t.standard='ERC-20' AND r.method='0xa9059cbb' THEN 'ERC-20 transfer'
           WHEN t.standard='ERC-20' AND r.method='0x095ea7b3' THEN 'Token approval'
           WHEN t.standard='ERC-721' AND r.method IN ('0x23b872dd','0x42842e0e','0xb88d4fde') THEN 'NFT transfer'
           WHEN EXISTS(SELECT FROM nft_trades n WHERE n.tx_hash=r.hash) THEN 'NFT sale'
           ELSE NULL END AS label,r.gas_used FROM recent r LEFT JOIN tokens t ON r.to_address=t.address
    ) SELECT jsonb_build_object('label',label,'gas',percentile_disc(0.5) WITHIN GROUP (ORDER BY gas_used),
        'count',count(*)) FROM categorized WHERE label IS NOT NULL GROUP BY label ORDER BY count(*) DESC,label")
        .fetch_all(&mut *db).await?;
    db.commit().await?;
    let observations:Vec<Value>=sqlx::query_scalar(&format!("SELECT jsonb_build_object('block',block_number,'time',observed,'low',quotes->>0,'average',quotes->>1,'high',quotes->>2) {SAMPLE_SCOPE}
        AND jsonb_typeof(quotes)='array' ORDER BY observed DESC LIMIT 50")).bind(cfg.chain_id).fetch_all(&cfg.db).await?;
    let history: Vec<Value>=sqlx::query_scalar(&format!("SELECT jsonb_build_object('time',(observed/300)*300,'low',round(avg((quotes->>0)::numeric))::text,
        'average',round(avg((quotes->>1)::numeric))::text,'high',round(avg((quotes->>2)::numeric))::text) {SAMPLE_SCOPE}
        AND observed>=extract(epoch from now())::bigint-86400 AND jsonb_typeof(quotes)='array' GROUP BY observed/300 ORDER BY observed/300"))
        .bind(cfg.chain_id).fetch_all(&cfg.db).await?;
    Ok(Json(
        json!({"summary":summary,"actions":actions,"quote":recent_sample(&cfg).await?,"heat":heat,"history":history,"guzzlers":ranks[0],"spenders":ranks[1],"prices":prices,"observations":observations}),
    ))
}
