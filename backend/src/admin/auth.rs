use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    digest, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use sqlx::FromRow;
use std::num::NonZeroU32;

const ROUNDS: NonZeroU32 = NonZeroU32::new(600_000).unwrap();
static HASHING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);
const SETUP_LOCK: i64 = 685007221;

#[derive(serde::Serialize, FromRow)]
pub(super) struct Staff {
    pub id: String,
    pub login: String,
    pub role: String,
}
impl Staff {
    pub fn actor(&self) -> String {
        format!("staff:{}", self.login)
    }
}

fn random<const N: usize>() -> AdminResult<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| internal())?;
    Ok(bytes)
}
fn token() -> AdminResult<String> {
    Ok(URL_SAFE_NO_PAD.encode(random::<32>()?))
}
fn digest_token(value: &str) -> Vec<u8> {
    digest::digest(&digest::SHA256, value.as_bytes())
        .as_ref()
        .to_vec()
}
pub(super) fn credential(h: &HeaderMap) -> AdminResult<&str> {
    h.get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|v| v.len() == 43)
        .ok_or_else(unauthorized)
}
pub(super) async fn session(cfg: &Config, h: &HeaderMap) -> AdminResult<Staff> {
    sqlx::query_as("SELECT u.id::text,u.login,u.role FROM admin_sessions s JOIN admin_users u ON u.id=s.user_id WHERE s.digest=$1 AND s.expires>now() AND u.enabled")
    .bind(digest_token(credential(h)?)).fetch_optional(&cfg.db).await.map_err(db)?.ok_or_else(unauthorized)
}
fn login_name(a: &Value) -> AdminResult<String> {
    let login = a["login"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !(2..=64).contains(&login.len())
        || !login
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._@-".contains(&c))
    {
        return Err(bad(
            "Enter a login name of 2 to 64 letters, numbers, or . _ @ -",
        ));
    }
    Ok(login)
}
fn password(a: &Value, new: bool) -> AdminResult<String> {
    let p = a["password"].as_str().unwrap_or("");
    if p.len() > 256 || p.is_empty() || new && p.chars().count() < 12 {
        return Err(bad("Use a password of 12 to 256 characters."));
    }
    Ok(p.to_owned())
}
async fn password_hash(salt: Vec<u8>, pw: String) -> AdminResult<Vec<u8>> {
    let permit = HASHING.try_acquire().map_err(|_| {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Please try again shortly.".into(),
        )
    })?;
    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let mut hash = [0; 32];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            ROUNDS,
            &salt,
            pw.as_bytes(),
            &mut hash,
        );
        hash.to_vec()
    });
    task.await.map_err(|_| internal())
}
async fn limit(cfg: &Config, name: &str) -> AdminResult<()> {
    let bucket = i16::from(digest_token(name)[0]);
    let permitted:Option<i32>=sqlx::query_scalar("INSERT INTO admin_login_limits(bucket,attempts,until_time) VALUES($1,1,now()+interval '10 minutes') ON CONFLICT(bucket) DO UPDATE SET attempts=CASE WHEN admin_login_limits.until_time<=now() THEN 1 ELSE admin_login_limits.attempts+1 END,until_time=CASE WHEN admin_login_limits.until_time<=now() THEN excluded.until_time ELSE admin_login_limits.until_time END WHERE admin_login_limits.until_time<=now() OR admin_login_limits.attempts<20 RETURNING attempts")
    .bind(bucket).fetch_optional(&cfg.db).await.map_err(db)?;
    if permitted.is_none() {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Too many attempts. Please try again later.".into(),
        ));
    }
    Ok(())
}
pub(super) async fn login(
    State(cfg): State<Config>,
    Json(a): Json<Value>,
) -> AdminResult<Json<Value>> {
    let login = login_name(&a)?;
    let pw = password(&a, false)?;
    limit(&cfg, &login).await?;
    let row: Option<(String, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "SELECT id::text,salt,password_hash FROM admin_users WHERE login=$1 AND enabled",
    )
    .bind(&login)
    .fetch_optional(&cfg.db)
    .await
    .map_err(db)?;
    let salt = row
        .as_ref()
        .map(|r| r.1.clone())
        .unwrap_or_else(|| vec![0; 16]);
    let derived = password_hash(salt, pw).await?;
    let Some((id, _, expected)) = row else {
        return Err(unauthorized());
    };
    use subtle::ConstantTimeEq;
    if !bool::from(derived.ct_eq(&expected)) {
        return Err(unauthorized());
    }
    let secret = token()?;
    let mut tx = cfg.db.begin().await.map_err(db)?;
    sqlx::query("DELETE FROM admin_sessions WHERE expires<=now()")
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    sqlx::query("INSERT INTO admin_sessions(digest,user_id,expires) VALUES($1,$2::text::uuid,now()+interval '8 hours')").bind(digest_token(&secret)).bind(id).execute(&mut *tx).await.map_err(db)?;
    sqlx::query("INSERT INTO admin_audit(actor,operation,status) VALUES($1,'sign_in','ok')")
        .bind(format!("staff:{login}"))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(json!({"session":secret})))
}
pub(super) async fn logout(State(cfg): State<Config>, h: HeaderMap) -> AdminResult<Json<Value>> {
    if let Ok(t) = credential(&h) {
        sqlx::query("DELETE FROM admin_sessions WHERE digest=$1")
            .bind(digest_token(t))
            .execute(&cfg.db)
            .await
            .map_err(db)?;
    }
    Ok(Json(json!({"ok":true})))
}
pub(super) async fn me(State(cfg): State<Config>, h: HeaderMap) -> AdminResult<Json<Staff>> {
    Ok(Json(session(&cfg, &h).await?))
}
async fn lock(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> AdminResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(SETUP_LOCK)
        .execute(&mut **tx)
        .await
        .map_err(db)?;
    Ok(())
}
pub async fn bootstrap(cfg: &Config) -> AdminResult<String> {
    let mut tx = cfg.db.begin().await.map_err(db)?;
    lock(&mut tx).await?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT FROM admin_users)")
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
    if exists {
        return Err(conflict(
            "An administrator already exists. Ask an owner for an invitation.",
        ));
    }
    let t = token()?;
    sqlx::query("DELETE FROM admin_invitations WHERE issuer='bootstrap'")
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    sqlx::query(
        "INSERT INTO admin_invitations VALUES($1,'owner','bootstrap',now()+interval '30 minutes')",
    )
    .bind(digest_token(&t))
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(t)
}
pub(super) async fn setup(
    State(cfg): State<Config>,
    Json(a): Json<Value>,
) -> AdminResult<Json<Value>> {
    let t = a["invitation"]
        .as_str()
        .filter(|s| s.len() == 43)
        .ok_or_else(|| bad("Enter a valid invitation."))?;
    let login = login_name(&a)?;
    let pw = password(&a, true)?;
    let mut tx = cfg.db.begin().await.map_err(db)?;
    lock(&mut tx).await?;
    let (role, issuer): (String, String) = sqlx::query_as(
        "DELETE FROM admin_invitations WHERE digest=$1 AND expires>now() RETURNING role,issuer",
    )
    .bind(digest_token(t))
    .fetch_optional(&mut *tx)
    .await
    .map_err(db)?
    .ok_or_else(|| bad("This invitation has expired or was already used."))?;
    if issuer != "bootstrap" {
        let active:bool=sqlx::query_scalar("SELECT EXISTS(SELECT FROM admin_users WHERE 'staff:'||login=$1 AND role='owner' AND enabled)").bind(&issuer).fetch_one(&mut *tx).await.map_err(db)?;
        if !active {
            return Err(forbidden());
        }
    }
    let salt = random::<16>()?.to_vec();
    let hash = password_hash(salt.clone(), pw).await?;
    let result=sqlx::query("INSERT INTO admin_users(login,role,salt,password_hash) VALUES($1,$2,$3,$4) ON CONFLICT DO NOTHING").bind(&login).bind(role).bind(salt).bind(hash).execute(&mut *tx).await.map_err(db)?;
    if result.rows_affected() != 1 {
        return Err(conflict("That login name is taken."));
    }
    sqlx::query("INSERT INTO admin_audit(actor,operation,status,subject) VALUES($1,'accept_invitation','ok',$2)").bind(issuer).bind(login).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(json!({"ok":true})))
}
async fn owner_lock(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user: &Staff,
) -> AdminResult<()> {
    lock(tx).await?;
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM admin_users WHERE id::text=$1 AND role='owner' AND enabled)",
    )
    .bind(&user.id)
    .fetch_one(&mut **tx)
    .await
    .map_err(db)?;
    if !active {
        return Err(forbidden());
    }
    Ok(())
}
pub(super) async fn accounts(
    cfg: &Config,
    user: &Staff,
    name: &str,
    a: &Value,
) -> AdminResult<Value> {
    if name == "list_admins" {
        let rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'login',login,'role',role,'enabled',enabled,'createdAt',created_at) FROM admin_users ORDER BY login").fetch_all(&cfg.db).await.map_err(db)?;
        return Ok(json!({"items":rows}));
    }
    if name == "invite_admin" {
        let role = a["role"]
            .as_str()
            .filter(|r| matches!(*r, "owner" | "reviewer" | "viewer"))
            .ok_or_else(|| bad("Select a role."))?;
        let mut tx = cfg.db.begin().await.map_err(db)?;
        owner_lock(&mut tx, user).await?;
        let t = token()?;
        sqlx::query("INSERT INTO admin_invitations VALUES($1,$2,$3,now()+interval '30 minutes')")
            .bind(digest_token(&t))
            .bind(role)
            .bind(user.actor())
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)?;
        return Ok(json!({"invitation":t}));
    }
    let login = login_name(a)?;
    let enabled = a["enabled"]
        .as_bool()
        .ok_or_else(|| bad("Select an account state."))?;
    if user.login == login {
        return Err(bad("Choose another account."));
    }
    let mut tx = cfg.db.begin().await.map_err(db)?;
    owner_lock(&mut tx, user).await?;
    let remaining: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM admin_users WHERE role='owner' AND enabled AND login<>$1)",
    )
    .bind(&login)
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;
    if !enabled && !remaining {
        return Err(conflict("Keep at least one enabled owner."));
    }
    let change = sqlx::query("UPDATE admin_users SET enabled=$1 WHERE login=$2 RETURNING id")
        .bind(enabled)
        .bind(&login)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    if change.rows_affected() == 0 {
        return Err(bad("Unknown account."));
    }
    sqlx::query(
        "DELETE FROM admin_sessions WHERE user_id=(SELECT id FROM admin_users WHERE login=$1)",
    )
    .bind(&login)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    sqlx::query("DELETE FROM admin_invitations WHERE issuer=$1")
        .bind(format!("staff:{login}"))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(json!({"ok":true}))
}
