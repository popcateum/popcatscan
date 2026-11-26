use crate::api::{ApiError, Config, Pagination, Result, normalize_hex, snapshot};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Postgres, QueryBuilder};

#[derive(Deserialize)]
pub(super) struct MessageSearch {
    address: Option<String>,
    q: Option<String>,
}
fn optional_hex(v: &Option<String>, digits: usize) -> Result<Option<String>> {
    v.as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_hex(s, digits))
        .transpose()
}

pub(super) async fn messages(
    State(cfg): State<Config>,
    Query(s): Query<MessageSearch>,
    Query(p): Query<Pagination>,
) -> Result<Json<Value>> {
    let w = p.window()?;
    let addr = optional_hex(&s.address, 40)?;
    let term = s.q.unwrap_or_default();
    if term.len() > 256 {
        return Err(ApiError::BadRequest("Search up to 256 UTF-8 bytes."));
    }
    let cond="FROM transactions t WHERE t.to_address IS NOT NULL AND more_input_text(t.input) IS NOT NULL
       AND ($1::text IS NULL OR t.from_address=$1 OR t.to_address=$1) AND ($2='' OR strpos(lower(more_input_text(t.input)),lower($2))>0)";
    let mut db = snapshot(&cfg.db).await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT count(*) {cond}"))
        .bind(&addr)
        .bind(&term)
        .fetch_one(&mut *db)
        .await?;
    let items:Vec<Value>=sqlx::query_scalar(&format!("WITH selected AS (SELECT t.hash,t.block_number,t.transaction_index,t.from_address,t.to_address,more_input_text(t.input) AS message {cond} ORDER BY t.block_number DESC,t.transaction_index DESC LIMIT $3 OFFSET $4)
        SELECT jsonb_build_object('hash',s.hash,'block',s.block_number,'from',s.from_address,'to',s.to_address,'message',s.message,'timestamp',b.timestamp)
        FROM selected s JOIN blocks b ON b.number=s.block_number ORDER BY s.block_number DESC,s.transaction_index DESC"))
        .bind(addr).bind(term).bind(w.size).bind(w.offset).fetch_all(&mut *db).await?;
    Ok(Json(
        json!({"items":items,"total":total,"page":w.page,"pageSize":w.size}),
    ))
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Filters {
    kind: Option<String>,
    from: Option<String>,
    to: Option<String>,
    token: Option<String>,
    method: Option<String>,
    min_block: Option<i64>,
    max_block: Option<i64>,
    after: Option<i64>,
    before: Option<i64>,
    min: Option<String>,
    max: Option<String>,
    status: Option<String>,
}
impl Filters {
    fn validate(&mut self) -> Result<()> {
        self.from = optional_hex(&self.from, 40)?;
        self.to = optional_hex(&self.to, 40)?;
        self.token = optional_hex(&self.token, 40)?;
        self.method = optional_hex(&self.method, 8)?;
        if !matches!(
            self.kind.as_deref(),
            None | Some("all" | "transaction" | "internal" | "ERC-20" | "ERC-721" | "ERC-1155")
        ) || !matches!(self.status.as_deref(), None | Some("success" | "failed"))
        {
            return Err(ApiError::BadRequest("Unknown transaction type or status."));
        }
        if [self.min_block, self.max_block, self.after, self.before]
            .into_iter()
            .flatten()
            .any(|i| i < 0)
            || self
                .min_block
                .zip(self.max_block)
                .is_some_and(|(a, b)| a > b)
            || self.after.zip(self.before).is_some_and(|(a, b)| a > b)
        {
            return Err(ApiError::BadRequest("Enter a valid block or date range."));
        }
        for n in [&self.min, &self.max].into_iter().flatten() {
            let (whole, fraction) = n.split_once('.').unwrap_or((n, ""));
            if whole.is_empty()
                || whole.len() > 78
                || fraction.len() > 78
                || !whole
                    .bytes()
                    .chain(fraction.bytes())
                    .all(|b| b.is_ascii_digit())
            {
                return Err(ApiError::BadRequest("Enter a nonnegative decimal amount."));
            }
        }
        Ok(())
    }
    fn query(&self, count: bool) -> QueryBuilder<'_, Postgres> {
        let native = "SELECT t.hash,t.block_number,t.transaction_index AS pos,-1::bigint AS sub,-1::bigint AS batch,'transaction' AS kind,t.from_address AS src,t.to_address AS dst,t.value AS amount,18 AS decimals,NULL::text AS token,NULL::text AS symbol,NULL::text AS token_id,t.status,left(t.input,10) AS method FROM transactions t";
        let token = "SELECT t.hash,e.block_number,t.transaction_index,e.log_index,e.batch_index,k.standard,e.from_address,e.to_address,e.amount,CASE WHEN k.standard='ERC-20' THEN k.decimals ELSE 0 END,e.contract_address,k.symbol,e.token_id::text,t.status,left(t.input,10) FROM token_transfers e JOIN tokens k ON k.address=e.contract_address JOIN transactions t ON t.hash=e.tx_hash";
        let internal = "SELECT t.hash,c.block_number,t.transaction_index,c.position::bigint,-1::bigint,'internal',c.data->>'from',c.data->>'to',(c.data->>'value')::numeric,18,NULL::text,NULL::text,NULL::text,(c.data->>'success')::bool,NULL::text FROM wallet_internal_calls c JOIN transactions t ON t.hash=c.data->>'hash'";
        let select = if count {
            "SELECT count(*)"
        } else {
            "SELECT jsonb_build_object('hash',x.hash,'block',x.block,'kind',x.kind,'from',x.src,'to',x.dst,'amount',x.amount::text,'decimals',x.decimals,'token',x.token,'symbol',x.symbol,'tokenId',x.token_id,'status',x.status,'method',x.method,'timestamp',b.timestamp)"
        };
        let mut q = QueryBuilder::new(select);
        q.push(" FROM (").push(native).push(" UNION ALL ").push(token).push(" UNION ALL ").push(internal).push(") AS x(hash,block,pos,sub,batch,kind,src,dst,amount,decimals,token,symbol,token_id,status,method) JOIN blocks b ON b.number=x.block WHERE TRUE");
        for (col, val) in [
            ("kind", self.kind.as_deref().filter(|s| *s != "all")),
            ("src", self.from.as_deref()),
            ("dst", self.to.as_deref()),
            ("token", self.token.as_deref()),
            ("method", self.method.as_deref()),
        ] {
            if let Some(v) = val {
                q.push(" AND x.").push(col).push("=").push_bind(v);
            }
        }
        for (op, v) in [
            ("x.block>=", self.min_block),
            ("x.block<=", self.max_block),
            ("b.timestamp>=", self.after),
            ("b.timestamp<=", self.before),
        ] {
            if let Some(n) = v {
                q.push(" AND ").push(op).push_bind(n);
            }
        }
        for (op, v) in [(">=", &self.min), ("<=", &self.max)] {
            if let Some(n) = v {
                q.push(" AND x.amount")
                    .push(op)
                    .push_bind(n)
                    .push("::text::numeric * power(10::numeric,x.decimals)");
            }
        }
        if let Some(v) = &self.status {
            q.push(" AND x.status=").push_bind(v == "success");
        }
        q
    }
}

pub(super) async fn filter(
    State(cfg): State<Config>,
    Query(mut f): Query<Filters>,
    Query(p): Query<Pagination>,
) -> Result<Json<Value>> {
    f.validate()?;
    let w = p.window()?;
    let mut db = snapshot(&cfg.db).await?;
    if let (Some(min), Some(max)) = (&f.min, &f.max)
        && sqlx::query_scalar::<_, bool>("SELECT $1::text::numeric>$2::text::numeric")
            .bind(min)
            .bind(max)
            .fetch_one(&mut *db)
            .await?
    {
        return Err(ApiError::BadRequest("Minimum amount exceeds the maximum."));
    }
    let total: i64 = f
        .query(true)
        .build_query_scalar()
        .fetch_one(&mut *db)
        .await?;
    let mut q = f.query(false);
    q.push(" ORDER BY x.block DESC,x.pos DESC,x.kind,x.sub,x.batch LIMIT ")
        .push_bind(w.size)
        .push(" OFFSET ")
        .push_bind(w.offset);
    let items: Vec<Value> = q.build_query_scalar().fetch_all(&mut *db).await?;
    Ok(Json(
        json!({"items":items,"total":total,"page":w.page,"pageSize":w.size}),
    ))
}
