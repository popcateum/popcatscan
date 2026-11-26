use super::*;
use axum::http::header;

#[derive(Deserialize)]
pub(super) struct Export {
    kind: String,
    #[serde(default)]
    address: String,
    wallet: Option<String>,
    token_id: Option<String>,
    start: Option<i64>,
    end: Option<i64>,
    range: Option<String>,
}
type Rows = Vec<Vec<Option<String>>>;
struct Selection<'a> {
    source: &'a str,
    fields: &'a str,
    columns: &'a str,
    filter: &'a str,
    order: &'a str,
}

const TRANSFER_SOURCE: &str = "token_transfers e JOIN tokens t ON t.address=e.contract_address JOIN blocks b ON b.number=e.block_number";
const TRANSFER_FIELDS: &str = "e.tx_hash,e.block_number::text,b.timestamp::text,e.from_address,e.to_address,e.contract_address,e.token_id::text,e.amount::text,e.log_index::text,e.batch_index::text";
const TRANSFER_COLUMNS: &str = "Transaction hash,Block,Unix timestamp,From,To,Contract,Token ID,Amount (base units),Log index,Batch index";
const PARTICIPANT: &str = "(e.from_address=f.address OR e.to_address=f.address)";

fn events(kind: &str) -> Result<Selection<'static>> {
    let (source, fields, columns, filter, order) = match kind {
        "transactions" => (
            "transactions e JOIN blocks b ON b.number=e.block_number",
            "e.hash,b.number::text,b.timestamp::text,e.from_address,e.to_address,e.value::text,e.gas_price::text,e.gas_used::text,e.status::text",
            "Transaction hash,Block,Unix timestamp,From,To,Value (wei),Gas price (wei),Gas used,Success",
            PARTICIPANT,
            "e.transaction_index",
        ),
        "internal" => (
            "wallet_internal_calls e JOIN blocks b ON b.number=e.block_number",
            "e.data->>'hash',b.number::text,b.timestamp::text,e.data->>'from',e.data->>'to',e.data->>'value',e.data->>'type'",
            "Transaction hash,Block,Unix timestamp,From,To,Value (wei),Call type",
            "(e.data->>'from'=f.address OR e.data->>'to'=f.address)",
            "e.position",
        ),
        "erc20" | "erc721" | "erc1155" | "nft" | "token-erc20" | "token-nft" | "mints" => {
            let filter = match kind {
                "erc20" => {
                    "(e.from_address=f.address OR e.to_address=f.address) AND t.standard='ERC-20'"
                }
                "erc721" => {
                    "(e.from_address=f.address OR e.to_address=f.address) AND t.standard='ERC-721'"
                }
                "erc1155" => {
                    "(e.from_address=f.address OR e.to_address=f.address) AND t.standard='ERC-1155'"
                }
                "nft" => {
                    "(e.from_address=f.address OR e.to_address=f.address) AND e.token_id IS NOT NULL"
                }
                "mints" => {
                    "e.from_address='0x0000000000000000000000000000000000000000' AND e.token_id IS NOT NULL"
                }
                "token-erc20" => {
                    "e.contract_address=f.address AND t.standard='ERC-20' AND (f.wallet='' OR e.from_address=f.wallet OR e.to_address=f.wallet)"
                }
                _ => {
                    "e.contract_address=f.address AND e.token_id IS NOT NULL AND (f.wallet='' OR e.from_address=f.wallet OR e.to_address=f.wallet) AND (f.token_id='' OR e.token_id::text=f.token_id)"
                }
            };
            (
                TRANSFER_SOURCE,
                TRANSFER_FIELDS,
                TRANSFER_COLUMNS,
                filter,
                "e.log_index,e.batch_index",
            )
        }
        "blocks" => (
            "blocks b",
            "b.number::text,b.timestamp::text,b.hash,b.miner,b.gas_used::text,b.transaction_count::text",
            "Block,Unix timestamp,Hash,Producer,Gas used,Transactions",
            "b.miner=f.address",
            "b.hash",
        ),
        "verified" => (
            "live_verified_contracts e JOIN blocks b ON b.number=e.block_number AND b.hash=e.block_hash",
            "e.address,e.name,e.compiler,e.source_path,b.number::text,e.code_hash,'/contractsVerified/'||e.address",
            "Address,Name,Compiler,Source file,Verification block,Runtime code hash,Verified source URL",
            "true",
            "e.address",
        ),
        "trades" => (
            "nft_trades e JOIN blocks b ON b.number=e.block_number",
            "e.tx_hash,b.number::text,b.timestamp::text,e.marketplace,e.contract_address,e.token_id::text,e.buyer,e.seller,e.amount::text,e.payment_token,e.payment_amount::text",
            "Transaction hash,Block,Unix timestamp,Marketplace,Collection,Token ID,Buyer,Seller,Quantity,Payment token,Payment (base units)",
            "true",
            "e.log_index",
        ),
        "deposits" | "deposits-address" => (
            "blockchain_entries e JOIN blocks b ON b.number=e.block_number",
            "e.data->>'txHash',b.number::text,e.data->>'index',e.data->>'from',e.data->>'publicKey',e.data->>'amountGwei'",
            "Transaction hash,Block,Deposit index,From,Public key,Amount (gwei)",
            if kind == "deposits" {
                "e.kind='deposits'"
            } else {
                "e.kind='deposits' AND e.data->>'from'=f.address"
            },
            "e.position",
        ),
        "withdrawals" | "withdrawals-address" => (
            "blockchain_entries e JOIN blocks b ON b.number=e.block_number",
            "b.number::text,e.data->>'index',e.data->>'validatorIndex',e.data->>'to',e.data->>'amountGwei'",
            "Block,Withdrawal index,Validator index,Recipient,Amount (gwei)",
            if kind == "withdrawals" {
                "e.kind='withdrawals'"
            } else {
                "e.kind='withdrawals' AND e.data->>'to'=f.address"
            },
            "e.position",
        ),
        "nodes" => (
            "explorer_node_samples e JOIN blocks b ON b.number=e.block_number",
            "e.observed::text,b.number::text,e.client,e.peers::text,e.pending::text",
            "Observation (Unix),Block,Node client,Connected peers,Pending transactions",
            "e.genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash') AND e.chain_id=(SELECT value::bigint FROM explorer_meta WHERE key='chain_id')",
            "e.observed",
        ),
        "dex" => (
            "more_event_logs e JOIN blocks b ON b.number=e.block_number",
            "e.tx_hash,b.number::text,b.timestamp::text,e.address,e.log_index::text,e.topics[1],e.data",
            "Transaction hash,Block,Unix timestamp,Pool,Log index,Swap event,Encoded amounts",
            "cardinality(e.topics)=3 AND ((e.topics[1]='0xd78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822' AND length(e.data)=258) OR (e.topics[1]='0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67' AND length(e.data)=322))",
            "e.log_index",
        ),
        _ => return Err(ApiError::BadRequest("Choose a supported export type.")),
    };
    Ok(Selection {
        source,
        fields,
        columns,
        filter,
        order,
    })
}

async fn trace(cfg: &Config, hash: &str) -> Result<Rows> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT FROM transactions WHERE hash=$1)")
        .bind(hash)
        .fetch_one(&cfg.db)
        .await?;
    if !exists {
        return Err(ApiError::Missing);
    }
    let _slot = SLOTS.try_acquire().map_err(|_| ApiError::RpcUnavailable)?;
    let node = network(cfg).await?;
    let res=node.rpc_response("debug_traceTransaction",json!([hash,{"disableStorage":true,"disableStack":true,"enableMemory":false,"limit":1000,"timeout":"2s"}])).await?;
    let steps = res["result"]["structLogs"]
        .as_array()
        .ok_or(ApiError::BadRequest(
            "This node could not provide a VM trace for the transaction.",
        ))?;
    Ok(steps
        .iter()
        .take(1000)
        .map(|s| {
            ["pc", "op", "gas", "gasCost", "depth", "error"]
                .into_iter()
                .map(|k| match &s[k] {
                    Value::Null => None,
                    Value::String(v) => Some(v.clone()),
                    v => Some(v.to_string()),
                })
                .collect()
        })
        .collect())
}

pub(super) async fn download(
    State(cfg): State<Config>,
    Query(q): Query<Export>,
) -> Result<impl IntoResponse> {
    let no_address = matches!(
        q.kind.as_str(),
        "mints" | "verified" | "nodes" | "dex" | "trades" | "deposits" | "withdrawals"
    );
    let address = if no_address {
        String::new()
    } else {
        normalize_hex(&q.address, if q.kind == "vmtrace" { 64 } else { 40 })?
    };
    let filename = if address.is_empty() {
        q.kind.clone()
    } else {
        format!("{}-{address}", q.kind)
    };
    let wallet = q
        .wallet
        .filter(|s| !s.is_empty())
        .map(|s| normalize_hex(&s, 40))
        .transpose()?
        .unwrap_or_default();
    let token_id = q.token_id.unwrap_or_default();
    if token_id.len() > 78 || !token_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::BadRequest("Enter a valid token ID."));
    }
    let (start, end) = (q.start.unwrap_or(0), q.end.unwrap_or(i64::MAX));
    if start < 0 || start > end {
        return Err(ApiError::BadRequest("Enter a valid inclusive range."));
    }
    let (columns, rows): (&str, Rows) = if q.kind == "vmtrace" {
        (
            "Program counter,Opcode,Remaining gas,Gas cost,Depth,Error",
            trace(&cfg, &address).await?,
        )
    } else if matches!(q.kind.as_str(), "holders-erc20" | "holders-nft") {
        let nft = q.kind == "holders-nft";
        let balances = crate::assets::positive_balances("$1");
        let sql = format!(
            "WITH balances AS ({balances}) SELECT ARRAY[owner,token_id::text,quantity::text] FROM balances WHERE (token_id IS NOT NULL)=$2 ORDER BY quantity DESC,owner,token_id LIMIT 5000"
        );
        (
            "Address,Token ID,Balance (base units)",
            sqlx::query_scalar(&sql)
                .bind(&address)
                .bind(nft)
                .fetch_all(&cfg.db)
                .await?,
        )
    } else {
        let sel = events(&q.kind)?;
        let column = match q.range.as_deref() {
            Some("date") => "b.timestamp",
            None | Some("block") => "b.number",
            _ => return Err(ApiError::BadRequest("Choose a date or block range.")),
        };
        let sql=format!("WITH f AS (SELECT $1::text AS address,$2::text AS wallet,$3::text AS token_id)
               SELECT ARRAY[{}] FROM {} CROSS JOIN f WHERE {} AND {column} BETWEEN $4 AND $5 ORDER BY b.number,{} LIMIT 5000",sel.fields,sel.source,sel.filter,sel.order);
        let rows = sqlx::query_scalar(&sql)
            .bind(&address)
            .bind(&wallet)
            .bind(&token_id)
            .bind(start)
            .bind(end)
            .fetch_all(&cfg.db)
            .await?;
        (sel.columns, rows)
    };
    let mut csv = String::from("\u{feff}");
    csv.push_str(columns);
    csv.push_str("\r\n");
    for row in rows {
        for (i, value) in row.into_iter().enumerate() {
            if i > 0 {
                csv.push(',');
            }
            csv.push('"');
            let value = value.unwrap_or_default();
            if value.trim_start().starts_with(['=', '+', '-', '@']) {
                csv.push('\'');
            }
            csv.push_str(&value.replace('"', "\"\""));
            csv.push('"');
        }
        csv.push_str("\r\n");
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}.csv\""),
            ),
        ],
        csv,
    ))
}
