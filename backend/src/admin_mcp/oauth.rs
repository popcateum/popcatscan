use super::*;
use axum::{
    extract::{RawForm, RawQuery},
    response::Redirect,
};
use std::collections::BTreeMap;

type Params = BTreeMap<String, String>;
fn params(raw: &[u8]) -> Res<Params> {
    if raw.len() > 8192 {
        return Err(bad("invalid_request"));
    }
    let mut url = Url::parse("https://localhost").expect("constant URL");
    url.set_query(Some(
        std::str::from_utf8(raw).map_err(|_| bad("invalid_request"))?,
    ));
    let mut out = Params::new();
    for (k, v) in url.query_pairs() {
        if out.insert(k.into_owned(), v.into_owned()).is_some() {
            return Err(bad("invalid_request"));
        }
    }
    Ok(out)
}
fn field<'a>(p: &'a Params, k: &str) -> &'a str {
    p.get(k).map(String::as_str).unwrap_or_default()
}
fn grant() -> ErrMcp {
    bad("invalid_grant")
}
pub(super) async fn metadata() -> Res<Json<Value>> {
    let b = origin()?;
    Ok(Json(
        json!({"issuer":b,"authorization_endpoint":format!("{b}/oauth/authorize"),"token_endpoint":format!("{b}/oauth/token"),"revocation_endpoint":format!("{b}/oauth/revoke"),"code_challenge_methods_supported":["S256"],"grant_types_supported":["authorization_code","refresh_token"],"response_types_supported":["code"],"token_endpoint_auth_methods_supported":["none"],"scopes_supported":catalog::scopes()}),
    ))
}
pub(super) async fn protected() -> Res<Json<Value>> {
    let b = origin()?;
    Ok(Json(
        json!({"resource":format!("{b}/mcp"),"resource_name":"PopcatScan administration","authorization_servers":[b],"scopes_supported":catalog::scopes(),"bearer_methods_supported":["header"]}),
    ))
}
pub(super) async fn authorize(State(cfg): State<Config>, RawQuery(raw): RawQuery) -> Res<Redirect> {
    let p = params(raw.as_deref().unwrap_or_default().as_bytes())?;
    let client = uuid(field(&p, "client_id"))?;
    let b = origin()?;
    if field(&p, "response_type") != "code"
        || field(&p, "code_challenge_method") != "S256"
        || URL_SAFE_NO_PAD
            .decode(field(&p, "code_challenge"))
            .ok()
            .is_none_or(|v| v.len() != 32)
        || field(&p, "state").is_empty()
        || field(&p, "state").len() > 1024
        || field(&p, "resource") != format!("{b}/mcp")
    {
        return Err(bad("invalid_request"));
    }
    let mut db = cfg.db.begin().await?;
    let row=sqlx::query("SELECT version,scopes,redirect_uri FROM mcp_connections WHERE id::text=$1 AND enabled AND expires_at>now() AND (SELECT enabled FROM mcp_policy) FOR UPDATE")
        .bind(client).fetch_optional(&mut *db).await?.ok_or_else(||bad("invalid_client"))?;
    if row.get::<Option<String>, _>("redirect_uri").as_deref() != Some(field(&p, "redirect_uri")) {
        return Err(bad("invalid_redirect_uri"));
    }
    let allowed: Vec<String> = row.get("scopes");
    let mut scopes = match p.get("scope") {
        None => allowed.clone(),
        Some(s) => s.split_whitespace().map(str::to_owned).collect(),
    };
    scopes.sort();
    scopes.dedup();
    if scopes.is_empty() || !scopes.iter().all(|v| allowed.contains(v)) {
        return Err(bad("invalid_scope"));
    }
    sqlx::query("DELETE FROM mcp_consents WHERE expires_at<now()")
        .execute(&mut *db)
        .await?;
    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mcp_consents WHERE connection_id::text=$1 AND status='pending'",
    )
    .bind(client)
    .fetch_one(&mut *db)
    .await?;
    if active >= 60 {
        return Err(ErrMcp(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_pending_requests".into(),
        ));
    }
    let id:String=sqlx::query_scalar("INSERT INTO mcp_consents(connection_id,version,redirect_uri,scopes,challenge,state,resource,expires_at) VALUES($1::text::uuid,$2,$3,$4,$5,$6,$7,now()+interval '10 minutes') RETURNING id::text")
        .bind(client).bind(row.get::<i64,_>("version")).bind(field(&p,"redirect_uri")).bind(scopes).bind(field(&p,"code_challenge")).bind(field(&p,"state")).bind(field(&p,"resource")).fetch_one(&mut *db).await?;
    db.commit().await?;
    Ok(Redirect::to(&format!(
        "{b}/admin/ai/authorize?request={id}"
    )))
}
pub(super) async fn consent(cfg: &Config, name: &str, a: &Value) -> Res<Value> {
    let id = uuid(string(a, "id", 36)?)?;
    let mut db = cfg.db.begin().await?;
    let row=sqlx::query("SELECT q.redirect_uri,q.scopes,q.state,c.name FROM mcp_consents q JOIN mcp_connections c ON c.id=q.connection_id CROSS JOIN mcp_policy p WHERE q.id::text=$1 AND p.enabled AND c.enabled AND c.version=q.version AND least(c.expires_at,q.expires_at)>now() AND q.status='pending' FOR UPDATE OF q")
        .bind(id).fetch_optional(&mut *db).await?.ok_or_else(||bad("Consent request expired or no longer pending"))?;
    let redirect: String = row.get("redirect_uri");
    if name == "mcp_manage_consent_info" {
        return Ok(
            json!({"id":id,"name":row.get::<String,_>("name"),"scopes":row.get::<Vec<String>,_>("scopes"),"redirectUri":redirect}),
        );
    }
    let approve = a["approve"]
        .as_bool()
        .ok_or_else(|| bad("Invalid decision"))?;
    let mut dest = checked_url(&redirect).ok_or_else(grant)?;
    let code = if approve { Some(random("pc_")?) } else { None };
    sqlx::query("UPDATE mcp_consents SET code_hash=$2,status=$3,expires_at=now()+interval '2 minutes' WHERE id::text=$1")
        .bind(id).bind(code.as_deref().map(hash)).bind(if approve{"approved"}else{"denied"}).execute(&mut *db).await?;
    dest.query_pairs_mut()
        .append_pair("state", row.get::<&str, _>("state"));
    match code {
        Some(s) => {
            dest.query_pairs_mut().append_pair("code", &s);
        }
        None => {
            dest.query_pairs_mut().append_pair("error", "access_denied");
        }
    }
    db.commit().await?;
    Ok(json!({"location":dest.as_str()}))
}

// Callers hold a lock on the connection while creating a credential. Store only digests.
pub(super) async fn issue(
    db: &mut PgConnection,
    id: &str,
    version: i64,
    scopes: Vec<String>,
    secs: i32,
    family: Option<String>,
    refresh: Option<String>,
) -> Res<Value> {
    let token = random("pcs_")?;
    let family = family.unwrap_or(random("family_")?);
    let row=sqlx::query("INSERT INTO mcp_credentials(connection_id,version,scopes,family,access_hash,refresh_hash,resource,expires_at,refresh_expires_at)
        SELECT id,$2,$3,$4,$5,$6,$7,least(expires_at,now()+make_interval(secs=>$8)),CASE WHEN $6::text IS NULL THEN NULL ELSE least(expires_at,now()+interval '30 days') END FROM mcp_connections WHERE id::text=$1
        RETURNING id::text, floor(extract(epoch from (expires_at-now())))::int AS lifetime")
        .bind(id).bind(version).bind(&scopes).bind(family).bind(hash(&token)).bind(refresh.as_deref().map(hash)).bind(format!("{}/mcp",origin()?)).bind(secs as f64).fetch_one(db).await?;
    let mut out = json!({"id":row.get::<String,_>("id"),"token_type":"Bearer","access_token":token,"expires_in":row.get::<i32,_>("lifetime"),"scope":scopes.join(" ")});
    if let Some(refresh) = refresh {
        out["refresh_token"] = json!(refresh)
    }
    Ok(out)
}
pub(super) async fn token(State(cfg): State<Config>, RawForm(body): RawForm) -> Res<Json<Value>> {
    let p = params(&body)?;
    let client = uuid(field(&p, "client_id")).map_err(|_| grant())?;
    let resource = format!("{}/mcp", origin()?);
    if field(&p, "resource") != resource {
        return Err(bad("invalid_target"));
    }
    let mut db = cfg.db.begin().await?;
    if !sqlx::query_scalar::<_, bool>("SELECT enabled FROM mcp_policy FOR SHARE")
        .fetch_one(&mut *db)
        .await?
    {
        return Err(grant());
    }
    let version:i64=sqlx::query_scalar("SELECT version FROM mcp_connections WHERE id::text=$1 AND enabled AND expires_at>now() FOR UPDATE").bind(client).fetch_optional(&mut *db).await?.ok_or_else(grant)?;
    let (scopes, family) = match field(&p, "grant_type") {
        "authorization_code" => {
            let verifier = field(&p, "code_verifier");
            if !(43..=128).contains(&verifier.len())
                || !verifier
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
            {
                return Err(grant());
            }
            let scopes:Vec<String>=sqlx::query_scalar("UPDATE mcp_consents SET status='consumed' WHERE connection_id::text=$1 AND version=$2 AND code_hash=$3 AND resource=$4 AND redirect_uri=$5 AND challenge=$6 AND status='approved' AND expires_at>now() RETURNING scopes")
                .bind(client).bind(version).bind(hash(field(&p,"code"))).bind(&resource).bind(field(&p,"redirect_uri")).bind(hash(verifier)).fetch_optional(&mut *db).await?.ok_or_else(grant)?;
            (scopes, None)
        }
        "refresh_token" => {
            let row=sqlx::query("SELECT id::text AS id,family,scopes,revoked FROM mcp_credentials WHERE connection_id::text=$1 AND version=$2 AND refresh_hash=$3 AND resource=$4 AND refresh_expires_at>now() FOR UPDATE")
                .bind(client).bind(version).bind(hash(field(&p,"refresh_token"))).bind(&resource).fetch_optional(&mut *db).await?.ok_or_else(grant)?;
            let family: String = row.get("family");
            if row.get::<bool, _>("revoked") {
                sqlx::query("UPDATE mcp_credentials SET revoked=true WHERE family=$1")
                    .bind(&family)
                    .execute(&mut *db)
                    .await?;
                db.commit().await?;
                return Err(grant());
            }
            sqlx::query("UPDATE mcp_credentials SET revoked=true WHERE id::text=$1")
                .bind(row.get::<&str, _>("id"))
                .execute(&mut *db)
                .await?;
            (row.get::<Vec<String>, _>("scopes"), Some(family))
        }
        _ => return Err(bad("unsupported_grant_type")),
    };
    if let Some(scope) = p.get("scope") {
        let mut subset: Vec<_> = scope.split_whitespace().map(str::to_owned).collect();
        subset.sort();
        subset.dedup();
        if subset != scopes {
            return Err(bad("invalid_scope"));
        }
    }
    let mut value = issue(
        &mut db,
        client,
        version,
        scopes,
        900,
        family,
        Some(random("pcr_")?),
    )
    .await?;
    value.as_object_mut().unwrap().remove("id");
    db.commit().await?;
    Ok(Json(value))
}
pub(super) async fn revoke(State(cfg): State<Config>, RawForm(body): RawForm) -> Res<Json<Value>> {
    let p = params(&body)?;
    let client = uuid(field(&p, "client_id")).map_err(|_| bad("invalid_client"))?;
    let mut db = cfg.db.begin().await?;
    sqlx::query("SELECT id FROM mcp_connections WHERE id::text=$1 FOR UPDATE")
        .bind(client)
        .fetch_optional(&mut *db)
        .await?;
    sqlx::query("UPDATE mcp_credentials SET revoked=true WHERE family IN (SELECT family FROM mcp_credentials WHERE connection_id::text=$1 AND (access_hash=$2 OR refresh_hash=$2))").bind(client).bind(hash(field(&p,"token"))).execute(&mut *db).await?;
    db.commit().await?;
    Ok(Json(json!({})))
}
