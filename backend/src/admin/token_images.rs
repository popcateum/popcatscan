use crate::api::{ApiError, normalize_hex};

use super::*;

const PAGE_SIZE: usize = 25;
const NOT_INDEXED: (StatusCode, &str) = (
    StatusCode::NOT_FOUND,
    "No indexed token matches this address.",
);

fn address(args: &Value) -> AdminResult<String> {
    normalize_hex(args["address"].as_str().unwrap_or_default(), 40)
        .map_err(|_| bad("Enter a contract address."))
}

async fn list(cfg: &Config, args: &Value) -> AdminResult<Value> {
    let search = args["search"].as_str().unwrap_or_default().trim();
    if search.chars().count() > 160 {
        return Err(bad("Keep the token search under 160 characters."));
    }
    let standard = match args["kind"].as_str() {
        None | Some("all") => None,
        Some("ft") => Some(true),
        Some("nft") => Some(false),
        _ => return Err(bad("Choose a token type.")),
    };
    let page = args["page"].as_i64().unwrap_or(1).clamp(1, 100_000);
    let mut items: Vec<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object('address',t.address,'standard',t.standard,'name',t.name,'symbol',t.symbol,
             'hasLogo',EXISTS(SELECT FROM visible_token_profiles p WHERE p.address=t.address AND p.has_logo))
         FROM (
             SELECT t.* FROM tokens t
             WHERE ($2::boolean IS NULL OR (t.standard='ERC-20')=$2)
               AND ($1='' OR strpos(t.address,lower($1))>0 OR strpos(lower(t.name),lower($1))>0
                    OR strpos(lower(t.symbol),lower($1))>0)
               AND EXISTS (SELECT FROM token_transfers e WHERE e.contract_address=t.address)
             ORDER BY lower(coalesce(t.name,t.symbol,t.address)),t.address LIMIT $3 OFFSET $4
         ) t ORDER BY lower(coalesce(t.name,t.symbol,t.address)),t.address",
    )
    .bind(search)
    .bind(standard)
    .bind((PAGE_SIZE + 1) as i64)
    .bind((page - 1) * PAGE_SIZE as i64)
    .fetch_all(&cfg.db)
    .await
    .map_err(db)?;
    let has_more = items.len() > PAGE_SIZE;
    items.truncate(PAGE_SIZE);
    Ok(json!({"items":items,"page":page,"hasMore":has_more}))
}

async fn detail(cfg: &Config, address: &str) -> AdminResult<Value> {
    sqlx::query_scalar(
        "SELECT jsonb_build_object('address',t.address,'standard',t.standard,'name',t.name,'symbol',t.symbol,
            'revision',l.revision,'logoWebp',replace(encode(coalesce(l.image,s.logo_webp),'base64'), chr(10), ''),
            'hasAdminImage',l.image IS NOT NULL,'hasLogo',coalesce(v.has_logo,false))
         FROM tokens t LEFT JOIN admin_token_logos l USING (address)
         LEFT JOIN visible_token_profiles v USING (address)
         LEFT JOIN token_profile_submissions s ON s.id=v.logo_submission_id
         WHERE t.address=$1 AND EXISTS (SELECT FROM token_transfers e WHERE e.contract_address=t.address)",
    )
    .bind(address)
    .fetch_optional(&cfg.db)
    .await
    .map_err(db)?
    .ok_or_else(|| (NOT_INDEXED.0, NOT_INDEXED.1.into()))
}

fn expected_revision(args: &Value) -> AdminResult<Option<i64>> {
    match args.get("expectedRevision") {
        Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_i64()
            .filter(|r| *r > 0)
            .map(Some)
            .ok_or_else(|| bad("Invalid image revision.")),
        None => Err(bad("Reload the token image before editing it.")),
    }
}

async fn publish(cfg: &Config, address: &str, args: &Value) -> AdminResult<Value> {
    let expected = expected_revision(args)?;
    let encoded = args["logoWebp"]
        .as_str()
        .ok_or_else(|| bad("Choose an image."))?;
    let image = crate::token_profile::prepare_logo(Some(encoded.to_owned()), None)
        .await
        .map_err(|error| match error {
            ApiError::BadRequest(message) => bad(message),
            _ => internal(),
        })?
        .ok_or_else(|| bad("Choose an image."))?;

    let revision: Option<i64> = if let Some(expected) = expected {
        sqlx::query_scalar(
            "UPDATE admin_token_logos SET image=$2,revision=revision+1
             WHERE address=$1 AND revision=$3
               AND EXISTS (SELECT FROM token_transfers WHERE contract_address=$1)
             RETURNING revision",
        )
        .bind(address)
        .bind(image.webp)
        .bind(expected)
        .fetch_optional(&cfg.db)
        .await
        .map_err(db)?
    } else {
        sqlx::query_scalar(
            "INSERT INTO admin_token_logos(address,image)
             SELECT $1,$2 WHERE EXISTS (SELECT FROM token_transfers WHERE contract_address=$1)
             ON CONFLICT (address) DO NOTHING RETURNING revision",
        )
        .bind(address)
        .bind(image.webp)
        .fetch_optional(&cfg.db)
        .await
        .map_err(db)?
    };
    mutation_result(cfg, address, revision).await
}

async fn delete(cfg: &Config, address: &str, args: &Value) -> AdminResult<Value> {
    let expected = expected_revision(args)?
        .ok_or_else(|| bad("Choose a token with an administrator image."))?;
    let revision = sqlx::query_scalar(
        "UPDATE admin_token_logos SET image=NULL,revision=revision+1
         WHERE address=$1 AND revision=$2 AND image IS NOT NULL
           AND EXISTS (SELECT FROM token_transfers WHERE contract_address=$1)
         RETURNING revision",
    )
    .bind(address)
    .bind(expected)
    .fetch_optional(&cfg.db)
    .await
    .map_err(db)?;
    mutation_result(cfg, address, revision).await
}

async fn mutation_result(cfg: &Config, address: &str, revision: Option<i64>) -> AdminResult<Value> {
    if let Some(revision) = revision {
        return Ok(json!({"revision":revision}));
    }

    let indexed: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT FROM token_transfers WHERE contract_address=$1)")
            .bind(address)
            .fetch_one(&cfg.db)
            .await
            .map_err(db)?;
    if !indexed {
        return Err((NOT_INDEXED.0, NOT_INDEXED.1.into()));
    }
    Err(conflict(
        "The token image changed. Reload it before trying again.",
    ))
}

pub(super) async fn operation(cfg: &Config, name: &str, args: &Value) -> AdminResult<Value> {
    match name {
        "list_indexed_tokens" => list(cfg, args).await,
        "get_token_image" => detail(cfg, &address(args)?).await,
        "publish_token_image" => publish(cfg, &address(args)?, args).await,
        "delete_token_image" => delete(cfg, &address(args)?, args).await,
        _ => Err(bad("Unknown token image operation.")),
    }
}
