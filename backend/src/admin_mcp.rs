use crate::api::Config;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderValue, StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{any, get, post},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::Url;
use ring::{
    digest,
    rand::{SecureRandom, SystemRandom},
};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};

mod catalog;
mod management;
mod oauth;
mod transport;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/mcp", any(transport::mcp))
        .route(
            "/.well-known/oauth-authorization-server",
            get(oauth::metadata),
        )
        .route(
            "/.well-known/oauth-protected-resource",
            get(oauth::protected),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(oauth::protected),
        )
        .route("/oauth/authorize", get(oauth::authorize))
        .route("/oauth/token", post(oauth::token))
        .route("/oauth/revoke", post(oauth::revoke))
        .route_layer(middleware::from_fn(headers))
        .layer(DefaultBodyLimit::max(64 * 1024))
}

async fn headers(req: axum::extract::Request, next: middleware::Next) -> Response {
    let origin = req.headers().get(header::ORIGIN).cloned();
    if origin.as_ref().is_some_and(|s| {
        !s.to_str()
            .is_ok_and(|s| allowed_origins().iter().any(|value| value == s))
    }) {
        return ErrMcp(StatusCode::FORBIDDEN, "invalid_origin".into()).into_response();
    }
    let mut response = if req.method() == axum::http::Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    let h = response.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Some(origin) = origin {
        h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        h.append(header::VARY, HeaderValue::from_static("Origin"));
        h.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, HeaderValue::from_static("authorization, content-type, mcp-protocol-version, mcp-method, mcp-name, mcp-session-id, last-event-id"));
        h.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, OPTIONS"),
        );
        h.insert(
            header::ACCESS_CONTROL_EXPOSE_HEADERS,
            HeaderValue::from_static("www-authenticate, mcp-protocol-version"),
        );
    }
    response
}

#[derive(Debug)]
struct ErrMcp(StatusCode, String);
type Res<T> = Result<T, ErrMcp>;
fn bad(msg: &str) -> ErrMcp {
    ErrMcp(StatusCode::BAD_REQUEST, msg.into())
}
fn denied(msg: &str) -> ErrMcp {
    ErrMcp(StatusCode::FORBIDDEN, msg.into())
}
fn missing() -> ErrMcp {
    ErrMcp(
        StatusCode::NOT_FOUND,
        "Unknown connection or request".into(),
    )
}
fn invalid_token() -> ErrMcp {
    ErrMcp(StatusCode::UNAUTHORIZED, "invalid_token".into())
}
impl From<sqlx::Error> for ErrMcp {
    fn from(value: sqlx::Error) -> Self {
        tracing::error!(error=%value,"MCP database operation failed");
        Self(
            StatusCode::SERVICE_UNAVAILABLE,
            "Operation temporarily unavailable".into(),
        )
    }
}
impl IntoResponse for ErrMcp {
    fn into_response(self) -> Response {
        let mut response = (self.0, Json(json!({"error":self.1}))).into_response();
        if self.0 == StatusCode::UNAUTHORIZED
            && let Ok(base) = origin()
            && let Ok(header) = HeaderValue::from_str(&format!(
                "Bearer resource_metadata=\"{base}/.well-known/oauth-protected-resource/mcp\""
            ))
        {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, header);
        }
        response
    }
}

fn checked_url(raw: &str) -> Option<Url> {
    let url = Url::parse(raw).ok()?;
    let local = url
        .host_str()
        .is_some_and(|host| matches!(host, "localhost" | "127.0.0.1" | "[::1]"));
    ((url.scheme() == "https" || (url.scheme() == "http" && local))
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none())
    .then_some(url)
}
fn origin() -> Res<String> {
    let raw = std::env::var("PROFILE_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:3000".into());
    let Some(url) = checked_url(&raw) else {
        return Err(ErrMcp(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invalid PROFILE_ORIGIN".into(),
        ));
    };
    let base = url.origin().ascii_serialization();
    if raw.trim_end_matches('/') != base {
        return Err(ErrMcp(
            StatusCode::SERVICE_UNAVAILABLE,
            "Invalid PROFILE_ORIGIN".into(),
        ));
    }
    Ok(base)
}
fn allowed_origins() -> Vec<String> {
    let mut origins = origin().ok().into_iter().collect::<Vec<_>>();
    for raw in std::env::var("MCP_ALLOWED_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
    {
        if let Some(url) = checked_url(raw)
            && url.origin().ascii_serialization() == raw
        {
            origins.push(raw.into())
        }
    }
    origins
}
fn random(prefix: &str) -> Res<String> {
    let mut bytes = [0u8; 32];
    SystemRandom::new().fill(&mut bytes).map_err(|_| {
        ErrMcp(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Token generation failed".into(),
        )
    })?;
    Ok(format!("{prefix}{}", URL_SAFE_NO_PAD.encode(bytes)))
}
fn hash(raw: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, raw.as_bytes()).as_ref())
}
fn string<'a>(a: &'a Value, key: &str, max: usize) -> Res<&'a str> {
    let v = a[key].as_str().unwrap_or("").trim();
    if v.is_empty() || v.len() > max || v.chars().any(char::is_control) {
        return Err(bad(&format!("Invalid {key}")));
    }
    Ok(v)
}
fn uuid(s: &str) -> Res<&str> {
    if s.len() != 36
        || !s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(bad("Invalid ID"));
    }
    Ok(s)
}
#[derive(Clone, sqlx::FromRow)]
struct Principal {
    connection_id: String,
    credential_id: String,
    scopes: Vec<String>,
    report_actions: Vec<String>,
    report_categories: Vec<String>,
    daily_limit: i32,
}
const AUTH_SQL: &str = "SELECT c.id::text AS connection_id,t.id::text AS credential_id,ARRAY(SELECT unnest(t.scopes) INTERSECT SELECT unnest(c.scopes)) AS scopes,c.report_actions,c.report_categories,c.daily_limit FROM mcp_credentials t JOIN mcp_connections c ON t.connection_id=c.id CROSS JOIN mcp_policy p WHERE c.enabled AND p.enabled AND NOT t.revoked AND t.version=c.version AND t.access_hash=$1 AND t.resource=$2 AND least(c.expires_at,t.expires_at)>clock_timestamp()";
async fn principal(db: &mut PgConnection, secret: &str, write: bool) -> Res<Principal> {
    // Lock order matches management operations. Bound concurrent held transactions in transport.
    if write {
        if !sqlx::query_scalar::<_, bool>("SELECT enabled FROM mcp_policy FOR SHARE")
            .fetch_one(&mut *db)
            .await?
        {
            return Err(invalid_token());
        }
        sqlx::query("SELECT c.id FROM mcp_connections c JOIN mcp_credentials t ON c.id=t.connection_id WHERE t.access_hash=$1 FOR UPDATE OF c")
            .bind(secret).fetch_optional(&mut *db).await?;
    }
    let query = if write {
        format!("{AUTH_SQL} FOR SHARE OF t")
    } else {
        AUTH_SQL.to_owned()
    };
    sqlx::query_as(&query)
        .bind(secret)
        .bind(format!("{}/mcp", origin()?))
        .fetch_optional(&mut *db)
        .await?
        .ok_or_else(invalid_token)
}

pub async fn management(
    cfg: &Config,
    actor: &str,
    name: &str,
    args: &Value,
) -> Result<Value, (StatusCode, String)> {
    management::run(cfg, actor, name, args)
        .await
        .map_err(|e| (e.0, e.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_uses_the_rfc7636_s256_challenge() {
        assert_eq!(
            hash("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn callbacks_allow_https_and_local_development() {
        assert!(checked_url("https://client.example/callback?source=mcp").is_some());
        assert!(checked_url("http://127.0.0.1:4000/callback").is_some());
        for bad in [
            "https://user@client.example/cb",
            "http://client.example/cb",
            "https://client.example/#cb",
            "javascript:alert(1)",
        ] {
            assert!(checked_url(bad).is_none());
        }
    }

    #[test]
    fn direct_report_actions_require_triage_and_exclude_permanent_operations() {
        assert!(
            catalog::validate_scopes(&["reports:read".into(), "reports:apply".into()]).is_err()
        );
        let def = catalog::TOOLS
            .iter()
            .find(|t| t.name == "apply_report_action")
            .unwrap();
        let mut args = json!({"report_id":"00000000-0000-0000-0000-000000000001","expected_version":1,"idempotency_key":"decision-1","reason":"Observed link","action":"warn","hours":24});
        assert!(def.check(&args).is_ok());
        args["action"] = json!("restore");
        assert!(def.check(&args).is_err());
        args["action"] = json!("warn");
        args["hours"] = json!(169);
        assert!(def.check(&args).is_err());
    }
}
