use super::*;
use alloy_primitives::keccak256;
use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::FromRow;

#[derive(FromRow)]
struct Brand {
    revision: i64,
    header_title: Option<String>,
    display_name: Option<String>,
    currency_symbol: Option<String>,
    site_logo: Option<String>,
    chain_logo: Option<String>,
    favicon: Option<String>,
}
const DEFAULT_HEADER_TITLE: &str = "PopcatScan";
const COLUMNS: &str =
    "revision,header_title,display_name,currency_symbol,site_logo,chain_logo,favicon";

fn info(b: Brand) -> Value {
    let asset = |hash: Option<String>| hash.map(|s| format!("/branding/assets/{s}"));
    json!({"revision":b.revision,"headerTitle":b.header_title.as_deref().unwrap_or(DEFAULT_HEADER_TITLE),
        "displayName":b.display_name,"currencySymbol":b.currency_symbol,
        "siteLogo":asset(b.site_logo),"chainLogo":asset(b.chain_logo),"favicon":asset(b.favicon)})
}

pub(super) async fn current(db: &PgPool) -> Result<Value, sqlx::Error> {
    let b: Brand = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM admin_brand_versions ORDER BY revision DESC LIMIT 1"
    ))
    .fetch_one(db)
    .await?;
    Ok(info(b))
}
pub(super) async fn history(db: &PgPool) -> Result<Vec<Value>> {
    Ok(sqlx::query_scalar("SELECT jsonb_build_object('revision',revision,'headerTitle',coalesce(header_title,$1),'actor',actor,'at',created_at) FROM admin_brand_versions ORDER BY revision DESC LIMIT 50")
        .bind(DEFAULT_HEADER_TITLE).fetch_all(db).await?)
}

fn label(args: &Value, key: &str, max: usize) -> Result<Option<String>> {
    let Some(v) = args.get(key) else {
        return Ok(None);
    };
    if v.is_null() {
        return Ok(None);
    }
    let text = v.as_str().context("Invalid text setting.")?.trim();
    ensure!(
        !text.is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control),
        "{key} must contain 1–{max} characters without control characters."
    );
    if key == "currencySymbol" {
        ensure!(
            !text.contains(char::is_whitespace),
            "Currency symbol cannot contain spaces."
        );
    }
    Ok(Some(text.to_owned()))
}

async fn image(
    tx: &mut Transaction<'_, Postgres>,
    args: &Value,
    key: &str,
    previous: Option<String>,
) -> Result<Option<String>> {
    let Some(v) = args.get(key) else {
        return Ok(previous);
    };
    if v.is_null() {
        return Ok(None);
    }
    let encoded = v.as_str().context("Choose a static WebP image.")?;
    ensure!(encoded.len() <= 174764, "Image must be at most 128 KiB.");
    let bytes = STANDARD
        .decode(encoded)
        .ok()
        .context("Invalid image encoding.")?;
    ensure!(bytes.len() <= 128 * 1024, "Image must be at most 128 KiB.");
    let bytes = crate::token_profile::sanitize_admin_logo(&bytes)
        .context("Choose a valid static square WebP, 32–512 pixels and at most 128 KiB.")?;
    let digest = format!("{:x}", keccak256(&bytes));
    sqlx::query(
        "INSERT INTO admin_brand_assets(digest,image) VALUES($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(&digest)
    .bind(bytes)
    .execute(&mut **tx)
    .await?;
    Ok(Some(digest))
}

pub(super) async fn publish(
    tx: &mut Transaction<'_, Postgres>,
    actor: &str,
    name: &str,
    args: &Value,
) -> Result<Value> {
    let restore = name == "restore_branding";
    fields(
        args,
        if restore {
            &["restoreRevision"]
        } else {
            &[
                "headerTitle",
                "displayName",
                "currencySymbol",
                "siteLogo",
                "chainLogo",
                "favicon",
            ]
        },
    )?;
    let mut row: Brand = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM admin_brand_versions ORDER BY revision DESC LIMIT 1"
    ))
    .fetch_one(&mut **tx)
    .await?;
    ensure!(
        row.revision == expected(args)?,
        "Settings changed. Reload before applying changes."
    );
    if restore {
        let target = args["restoreRevision"]
            .as_i64()
            .context("Choose a published revision.")?;
        row = sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM admin_brand_versions WHERE revision=$1"
        ))
        .bind(target)
        .fetch_optional(&mut **tx)
        .await?
        .context("Unknown brand revision.")?;
    } else {
        if args.get("headerTitle").is_some() {
            row.header_title = label(args, "headerTitle", 64)?;
        }
        if args.get("displayName").is_some() {
            row.display_name = label(args, "displayName", 80)?;
        }
        if args.get("currencySymbol").is_some() {
            row.currency_symbol = label(args, "currencySymbol", 12)?;
        }
        row.site_logo = image(tx, args, "siteLogo", row.site_logo).await?;
        row.chain_logo = image(tx, args, "chainLogo", row.chain_logo).await?;
        row.favicon = image(tx, args, "favicon", row.favicon).await?;
    }
    let revision: i64 = sqlx::query_scalar(
        "INSERT INTO admin_brand_versions(header_title,display_name,currency_symbol,site_logo,chain_logo,favicon,actor)
         VALUES($1,$2,$3,$4,$5,$6,$7) RETURNING revision",
    )
    .bind(row.header_title)
    .bind(row.display_name)
    .bind(row.currency_symbol)
    .bind(row.site_logo)
    .bind(row.chain_logo)
    .bind(row.favicon)
    .bind(actor)
    .fetch_one(&mut **tx)
    .await?;
    Ok(json!({"revision":revision}))
}
