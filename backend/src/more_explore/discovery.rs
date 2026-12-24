use super::*;
use alloy_primitives::{Address, Bytes, I256, U256, keccak256};
use alloy_sol_types::{SolCall, SolValue, sol};
use sqlx::Row;

sol! {
    function set(address owner,string name);
    function nickname(address owner) view returns(string);
    function owners(string name) view returns(address[]);
}

#[derive(Deserialize, Default)]
pub(super) struct Search {
    q: Option<String>,
    label: Option<String>,
    page: Option<u32>,
    protocol: Option<String>,
    fee: Option<String>,
    tab: Option<String>,
}
fn text_query(opt: &Search) -> Result<&str> {
    let q = opt.q.as_deref().unwrap_or("").trim();
    if q.len() > 256 || q.chars().any(char::is_control) {
        return Err(ApiError::BadRequest(
            "Search accepts up to 256 bytes of text.",
        ));
    }
    Ok(q)
}
fn paging(opt: &Search) -> Result<(i64, i64)> {
    let page = i64::from(opt.page.unwrap_or(1));
    if page == 0 {
        return Err(ApiError::BadRequest("Page must be a positive number."));
    }
    Ok((page, (page - 1) * 25))
}

const LABELS: &str="WITH records AS (
 SELECT t.standard AS label, t.address, coalesce(nullif(t.name,''),t.symbol,t.address) AS name
 FROM tokens t WHERE EXISTS (SELECT FROM token_transfers e WHERE e.contract_address=t.address)
 UNION ALL SELECT 'Verified Contract',v.address,v.name FROM live_verified_contracts v JOIN blocks b ON b.hash=v.block_hash AND b.number=v.block_number
 UNION ALL SELECT 'Project Profile',p.address,coalesce(t.name,v.name,p.address) FROM approved_token_profiles p
 LEFT JOIN tokens t ON t.address=p.address LEFT JOIN live_verified_contracts v ON v.address=p.address
 UNION ALL SELECT 'System',address,name FROM system_addresses
 UNION ALL SELECT 'Bridge',r.address,r.address FROM blockchain_bridges r JOIN explorer_meta m ON m.key='chain_id' AND m.value=r.chain_id::text
 UNION ALL SELECT 'Beacon Deposit',r.address,r.address FROM blockchain_deposit_contracts r JOIN explorer_meta m ON m.key='chain_id' AND m.value=r.chain_id::text
)";
pub(super) async fn labels(
    State(cfg): State<Config>,
    Query(opt): Query<Search>,
) -> Result<Json<Value>> {
    let q = text_query(&opt)?.to_lowercase();
    let label = opt.label.as_deref().unwrap_or("");
    let (page, offset) = paging(&opt)?;
    let mut db = snapshot(&cfg.db).await?;
    let groups: Vec<Value>=sqlx::query_scalar(&format!("{LABELS} SELECT jsonb_build_object('label',label,'count',count(*)) FROM records GROUP BY label ORDER BY label")).fetch_all(&mut *db).await?;
    let filter =
        "FROM records WHERE label=$1 AND (strpos(lower(name),$2)>0 OR strpos(address,$2)>0)";
    let count: i64 = sqlx::query_scalar(&format!("{LABELS} SELECT count(*) {filter}"))
        .bind(label)
        .bind(&q)
        .fetch_one(&mut *db)
        .await?;
    let rows:Vec<Value>=sqlx::query_scalar(&format!("{LABELS} SELECT jsonb_build_object('address',address,'name',name) {filter} ORDER BY name,address LIMIT 25 OFFSET $3"))
        .bind(label).bind(&q).bind(offset).fetch_all(&mut *db).await?;
    db.commit().await?;
    Ok(Json(
        json!({"labels":groups,"rows":rows,"count":count,"page":page}),
    ))
}

const PNS: &str = "0x1149dba023cee0d895ad19060d91bfe28954debd";
const PNS_HASH: &str = "0x688f623f1b37da393699ed8193739893b56b60a27affd3403f3b3c483419f8eb";
pub(super) async fn names(
    State(cfg): State<Config>,
    Query(opt): Query<Search>,
) -> Result<Json<Value>> {
    let q = text_query(&opt)?;
    let (page, offset) = paging(&opt)?;
    let mut db = snapshot(&cfg.db).await?;
    let tip:Option<(i64,String,String)>=sqlx::query_as("SELECT number,hash,(SELECT value FROM explorer_meta WHERE key='genesis_hash') FROM blocks
        WHERE EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') AND EXISTS(SELECT FROM live_verified_contracts v JOIN blocks b ON b.hash=v.block_hash AND b.number=v.block_number WHERE v.address=$1 AND code_hash=$2) ORDER BY number DESC LIMIT 1")
        .bind(PNS).bind(PNS_HASH).fetch_optional(&mut *db).await?;
    let Some((height, hash, genesis)) = tip else {
        return Ok(Json(
            json!({"registry":null,"rows":[],"count":0,"page":page,"q":q}),
        ));
    };
    let selector = format!("{:#x}", Bytes::from_static(&setCall::SELECTOR));
    let scope = "FROM transactions t JOIN blocks b ON b.number=t.block_number WHERE t.to_address=$1 AND t.status AND left(t.input,10)=$2";
    let count: i64 = sqlx::query_scalar(&format!("SELECT count(*) {scope}"))
        .bind(PNS)
        .bind(&selector)
        .fetch_one(&mut *db)
        .await?;
    let records=sqlx::query(&format!("SELECT t.hash,t.from_address,t.input,t.block_number,b.timestamp {scope} ORDER BY t.block_number DESC,t.transaction_index DESC LIMIT 25 OFFSET $3"))
        .bind(PNS).bind(&selector).bind(offset).fetch_all(&mut *db).await?;
    db.commit().await?;
    let rows:Vec<Value>=records.into_iter().filter_map(|row|{
        let raw:String=row.get("input");
        let decoded=setCall::abi_decode_validate(&raw.parse::<Bytes>().ok()?).ok()?;
        Some(json!({"owner":format!("{:#x}",decoded.owner),"name":decoded.name,"sender":row.get::<String,_>("from_address"),
            "tx":row.get::<String,_>("hash"),"block":row.get::<i64,_>("block_number"),"time":row.get::<i64,_>("timestamp")}))
    }).collect();
    let mut addresses = Vec::<String>::new();
    let mut name = None;
    let mut issue = None;
    if !q.is_empty() {
        let address = q.parse::<Address>().ok();
        if q.starts_with("0x") && address.is_none() && q.len() == 42 {
            return Err(ApiError::BadRequest("Enter a valid address."));
        }
        let input = if let Some(owner) = address {
            nicknameCall { owner }.abi_encode()
        } else {
            ownersCall { name: q.to_owned() }.abi_encode()
        };
        let at = json!({"blockHash":hash,"requireCanonical":true});
        let (zero, chain, code) = tokio::join!(
            rpc(&cfg, "eth_getBlockByNumber", json!(["0x0", false])),
            rpc(&cfg, "eth_chainId", json!([])),
            rpc(&cfg, "eth_getCode", json!([PNS, at]))
        );
        let code = code
            .as_ref()
            .and_then(Value::as_str)
            .and_then(|v| v.parse::<Bytes>().ok());
        if zero.as_ref().and_then(|v| v["hash"].as_str()) != Some(&genesis)
            || chain.as_ref().and_then(quantity) != Some(cfg.chain_id as u64)
            || !code.is_some_and(|c| keccak256(c).to_string() == PNS_HASH)
        {
            issue = Some("The registry could not be verified at the indexed block.");
        } else {
            let output = rpc(
                &cfg,
                "eth_call",
                json!([{"to":PNS,"data":Bytes::from(input),"gas":"0x2faf080"},at]),
            )
            .await;
            let raw = output
                .as_ref()
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<Bytes>().ok());
            match (address, raw) {
                (Some(_), Some(bytes)) => {
                    name = String::abi_decode_validate(&bytes).ok();
                    if name.is_none() {
                        issue = Some("The registry returned an invalid nickname.");
                    }
                }
                (None, Some(bytes)) => {
                    if let Ok(items) = Vec::<Address>::abi_decode_validate(&bytes) {
                        addresses = items.into_iter().map(|a| format!("{a:#x}")).collect()
                    } else {
                        issue = Some("The registry returned an invalid owner list.");
                    }
                }
                _ => issue = Some("The registry is temporarily unavailable at this block."),
            }
        }
    }
    Ok(Json(
        json!({"registry":PNS,"block":height,"rows":rows,"count":count,"page":page,"q":q,"addresses":addresses,"name":name,"issue":issue}),
    ))
}

const SWAP_2: &str = "0xd78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822";
const SWAP_3: &str = "0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67";
const PAIR_2: &str = "0x0d3648bd0f6ba80134a33ba9275ac585d9d315f0ad8355cddefde31afa28d0e9";
const PAIR_3: &str = "0x783cca1c0412dd0d695e784568c96da2e9c22ff989357a2e8b1d9b2b4e6b7118";
fn deltas(raw: &str, v2: bool) -> Option<[String; 2]> {
    let data = raw.parse::<Bytes>().ok()?;
    if v2 {
        let (a, b, c, d) = <(U256, U256, U256, U256)>::abi_decode_params_validate(&data).ok()?;
        let net = |r: U256, s: U256| {
            if r >= s {
                (r - s).to_string()
            } else {
                format!("-{}", s - r)
            }
        };
        Some([net(a, c), net(b, d)])
    } else {
        if data.len() != 160 {
            return None;
        }
        Some([
            I256::from_raw(U256::from_be_slice(&data[..32])).to_string(),
            I256::from_raw(U256::from_be_slice(&data[32..64])).to_string(),
        ])
    }
}

pub(super) async fn dex(
    State(cfg): State<Config>,
    Query(opt): Query<Search>,
) -> Result<Json<Value>> {
    let q = text_query(&opt)?.to_ascii_lowercase();
    let (page, offset) = paging(&opt)?;
    let protocol = opt.protocol.as_deref().unwrap_or("all");
    if !["all", "v2", "v3"].contains(&protocol) {
        return Err(ApiError::BadRequest("Select V2 or V3 swaps."));
    }
    let fee = opt
        .fee
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>())
        .transpose()
        .map_err(|_| ApiError::BadRequest("Invalid V3 fee tier."))?;
    if fee.is_some_and(|v| v >= 1_000_000) {
        return Err(ApiError::BadRequest("Invalid V3 fee tier."));
    }
    let fee = fee.map(i64::from);
    let pairs = opt.tab.as_deref() == Some("pairs");
    let mut db = snapshot(&cfg.db).await?;
    let cutoff: i64 = sqlx::query_scalar(
        "SELECT coalesce((SELECT timestamp FROM blocks ORDER BY number DESC LIMIT 1),0) - 86400",
    )
    .fetch_one(&mut *db)
    .await?;
    let base=format!("WITH creations AS (
        SELECT DISTINCT ON (pool,proto) * FROM (SELECT
          '0x'||substring(data from CASE WHEN topics[1]='{PAIR_2}' THEN 27 ELSE 91 END for 40) AS pool,
          CASE WHEN topics[1]='{PAIR_2}' THEN 'v2' ELSE 'v3' END AS proto,
          '0x'||right(topics[2],40) AS token0,'0x'||right(topics[3],40) AS token1,CASE WHEN topics[1]='{PAIR_3}' THEN ('x'||right(topics[4],6))::bit(24)::int END AS fee, block_number AS created
          FROM more_event_logs WHERE (topics[1]='{PAIR_2}' AND cardinality(topics)=3 OR topics[1]='{PAIR_3}' AND cardinality(topics)=4) AND length(data)=130) c ORDER BY pool,proto,created),
        swaps AS (SELECT e.address AS pool,CASE WHEN topics[1]='{SWAP_2}' THEN 'v2' ELSE 'v3' END AS proto,
          e.data,e.tx_hash,e.block_number,e.log_index, '0x'||right(topics[3],40) AS recipient,b.timestamp
          FROM more_event_logs e JOIN blocks b ON b.number=e.block_number
          WHERE (topics[1]='{SWAP_2}' AND length(data)=258 OR topics[1]='{SWAP_3}' AND length(data)=322) AND cardinality(topics)=3),
        pools AS (SELECT coalesce(c.pool,s.pool) AS pool,coalesce(c.proto,s.proto) AS proto,c.token0,c.token1,c.created,c.fee,
          t0.symbol AS symbol0,t1.symbol AS symbol1,t0.decimals AS decimals0,t1.decimals AS decimals1,
          coalesce(s.n,0) AS swaps,coalesce(s.today,0) AS today FROM creations c FULL JOIN
          (SELECT pool,proto,count(*) AS n,count(*) FILTER(WHERE timestamp >= $3) AS today FROM swaps GROUP BY pool,proto) s USING(pool,proto)
          LEFT JOIN tokens t0 ON t0.address=c.token0 LEFT JOIN tokens t1 ON t1.address=c.token1),
        matched AS (SELECT * FROM pools WHERE ($4::bigint IS NULL OR fee=$4) AND ($1='all' OR proto=$1) AND ($2='' OR pool=$2 OR token0=$2 OR token1=$2
          OR strpos(lower(coalesce(symbol0,'')||'/'||coalesce(symbol1,'')),$2)>0))");
    let from = if pairs {
        " FROM matched p"
    } else {
        " FROM matched p JOIN swaps s USING(pool,proto)"
    };
    let count: i64 = sqlx::query_scalar(&format!("{base} SELECT count(*) {from}"))
        .bind(protocol)
        .bind(&q)
        .bind(cutoff)
        .bind(fee)
        .fetch_one(&mut *db)
        .await?;
    let detail = if pairs {
        " ORDER BY p.today DESC,p.swaps DESC,p.pool,p.proto"
    } else {
        " ORDER BY s.block_number DESC,s.log_index DESC"
    };
    let extra = if pairs {
        ""
    } else {
        "||jsonb_build_object('tx',s.tx_hash,'block',s.block_number,'log',s.log_index,'recipient',s.recipient,'time',s.timestamp,'data',s.data)"
    };
    let mut rows: Vec<Value> = sqlx::query_scalar(&format!(
        "{base} SELECT to_jsonb(p){extra} {from}{detail} LIMIT 25 OFFSET $5"
    ))
    .bind(protocol)
    .bind(q)
    .bind(cutoff)
    .bind(fee)
    .bind(offset)
    .fetch_all(&mut *db)
    .await?;
    for row in &mut rows {
        if let Some(raw) = row.as_object_mut().and_then(|r| r.remove("data")) {
            row["amounts"] = json!(raw.as_str().and_then(|s| deltas(s, row["proto"] == "v2")));
        }
    }
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM more_event_queue")
        .fetch_one(&mut *db)
        .await?;
    db.commit().await?;
    Ok(Json(
        json!({"rows":rows,"count":count,"page":page,"pending":pending}),
    ))
}
