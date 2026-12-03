//! Token Sanctum tương thích Laravel PHP.
//!
//! Chuỗi client là `{id}|{plain}`. Cột `token` là SHA-256 hex của `plain`.
//! `abilities` là JSON text (mặc định `["*"]`). `expires_at` null nghĩa là không hết hạn.
//! `last_used_at` được cập nhật khi token cũ hơn một phút, cùng nhịp Sanctum.

use laravel::db::{self, FromRow};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const USER_TYPE: &str = "App\\Modules\\WorldOS\\Models\\User";
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

pub fn sha256_hex(plain: &str) -> String {
    let digest = Sha256::digest(plain.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn split_token(header: &str) -> Option<(i64, String)> {
    let value = header
        .trim()
        .strip_prefix("Bearer ")
        .or_else(|| header.trim().strip_prefix("bearer "))
        .unwrap_or(header.trim());
    let (id, plain) = value.split_once('|')?;
    let id: i64 = id.parse().ok()?;
    if plain.is_empty() {
        return None;
    }
    Some((id, sha256_hex(plain)))
}

pub fn random_plain(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes).expect("os entropy");
    bytes
        .into_iter()
        .map(|byte| ALPHABET[(byte as usize) % ALPHABET.len()] as char)
        .collect()
}

/// `["*"]` cho mọi ability. Ability cụ thể phải có mặt trong mảng.
pub fn abilities_allow(stored: Option<&str>, required: &str) -> bool {
    let Some(stored) = stored.map(str::trim).filter(|value| !value.is_empty()) else {
        return false;
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(stored) else {
        return false;
    };
    items.iter().any(|item| {
        item.as_str()
            .is_some_and(|ability| ability == "*" || ability == required)
    })
}

pub fn password_matches(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}

pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    bcrypt::hash(password, 12)
}

#[derive(Debug, Clone)]
pub struct Principal {
    pub token_id: i64,
    pub user_id: i64,
}

#[derive(FromRow)]
struct TokenRow {
    id: i64,
    tokenable_id: i64,
    abilities: Option<String>,
}

#[derive(FromRow)]
struct UserRow {
    id: i64,
    name: String,
    email: String,
    password: String,
}

#[derive(FromRow)]
struct IdRow {
    id: i64,
}

/// Token còn hạn, không kiểm ability. Khớp middleware `auth:sanctum` của PHP.
pub async fn authenticate(header: &str) -> laravel::Result<Option<Principal>> {
    load_principal(header, None).await
}

pub async fn authorize(header: &str, ability: &str) -> laravel::Result<Option<Principal>> {
    load_principal(header, Some(ability)).await
}

async fn load_principal(header: &str, ability: Option<&str>) -> laravel::Result<Option<Principal>> {
    let Some((id, hash)) = split_token(header) else {
        return Ok(None);
    };
    let row = db::query!(
        "SELECT id, tokenable_id, abilities
         FROM personal_access_tokens
         WHERE id = {id}
           AND token = {hash}
           AND tokenable_type = {USER_TYPE}
           AND (expires_at IS NULL OR expires_at > CURRENT_TIMESTAMP)"
    )
    .select_one_as::<TokenRow>()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    if let Some(ability) = ability {
        if !abilities_allow(row.abilities.as_deref(), ability) {
            return Ok(None);
        }
    }
    db::query!(
        "UPDATE personal_access_tokens
         SET last_used_at = CURRENT_TIMESTAMP
         WHERE id = {id}
           AND (last_used_at IS NULL OR last_used_at < CURRENT_TIMESTAMP - INTERVAL '1 minute')"
    )
    .update()
    .await?;
    Ok(Some(Principal {
        token_id: row.id,
        user_id: row.tokenable_id,
    }))
}

pub struct PublicUser {
    pub id: i64,
    pub name: String,
    pub email: String,
}

pub async fn login(email: &str, password: &str) -> laravel::Result<Option<(PublicUser, String)>> {
    let user = db::query!(
        "SELECT id, name, email, password FROM users WHERE email = {email}"
    )
    .select_one_as::<UserRow>()
    .await?;
    let Some(user) = user else {
        return Ok(None);
    };
    if !password_matches(password, &user.password) {
        return Ok(None);
    }
    #[derive(FromRow)]
    struct AbilityRow { abilities: Option<String> }
    let user_id = user.id;
    let previous = db::query!(
        "SELECT abilities FROM personal_access_tokens WHERE tokenable_id = {user_id} AND tokenable_type = {USER_TYPE} ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<AbilityRow>()
    .await?
    .and_then(|row| row.abilities);
    let abilities = if email_listed("ADMIN_EMAILS", &user.email) {
        "[\"*\"]".to_string()
    } else {
        previous.unwrap_or_else(|| "[\"read\"]".to_string())
    };
    let token = issue_token(user.id, "auth_token", &abilities).await?;
    Ok(Some((
        PublicUser {
            id: user.id,
            name: user.name,
            email: user.email,
        },
        token,
    )))
}

pub fn registration_enabled() -> bool {
    match std::env::var("REGISTRATION_ENABLED").ok().as_deref().map(str::trim) {
        Some("1" | "true" | "TRUE" | "yes" | "YES") => true,
        Some("0" | "false" | "FALSE" | "no" | "NO") => false,
        _ => std::env::var("APP_ENV").ok().as_deref() != Some("production"),
    }
}

pub fn abilities_for(email: &str, existing_users: i64) -> &'static str {
    if existing_users == 0 || email_listed("ADMIN_EMAILS", email) {
        return "[\"*\"]";
    }
    if email_listed("OPERATOR_EMAILS", email) {
        return "[\"simulation:advance\",\"social:write\",\"read\"]";
    }
    "[\"read\"]"
}

fn email_listed(var: &str, email: &str) -> bool {
    std::env::var(var).ok().is_some_and(|list| {
        list.split(',').any(|item| item.trim().eq_ignore_ascii_case(email.trim()))
    })
}

pub async fn register(name: &str, email: &str, password: &str) -> laravel::Result<Result<(PublicUser, String), &'static str>> {
    if !registration_enabled() {
        return Ok(Err("Đăng ký đang tắt."));
    }
    if password.len() < 8 {
        return Ok(Err("Mật khẩu phải có ít nhất 8 ký tự."));
    }
    let existing = db::query!("SELECT id FROM users WHERE email = {email}")
        .select_one_as::<IdRow>()
        .await?;
    if existing.is_some() {
        return Ok(Err("Email đã được dùng."));
    }
    let password_hash = hash_password(password).map_err(|_| laravel::abort(500))?;
    let created = db::query!(
        "INSERT INTO users (name, email, password, created_at, updated_at)
         VALUES ({name}, {email}, {password_hash}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id"
    )
    .select_one_as::<IdRow>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    #[derive(FromRow)]
    struct Count { n: i64 }
    let existing_users = db::query!("SELECT COUNT(*)::bigint AS n FROM users")
        .select_one_as::<Count>()
        .await?
        .map(|row| row.n.saturating_sub(1))
        .unwrap_or(0);
    let abilities = abilities_for(email, existing_users);
    let token = issue_token(created.id, "auth_token", abilities).await?;
    Ok(Ok((
        PublicUser {
            id: created.id,
            name: name.to_string(),
            email: email.to_string(),
        },
        token,
    )))
}

pub async fn issue_token(user_id: i64, name: &str, abilities: &str) -> laravel::Result<String> {
    let plain = random_plain(40);
    let hash = sha256_hex(&plain);
    let created = db::query!(
        "INSERT INTO personal_access_tokens
            (tokenable_type, tokenable_id, name, token, abilities, created_at, updated_at)
         VALUES
            ({USER_TYPE}, {user_id}, {name}, {hash}, {abilities}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id"
    )
    .select_one_as::<IdRow>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(format!("{}|{plain}", created.id))
}

pub async fn revoke(header: &str) -> laravel::Result<bool> {
    let Some((id, hash)) = split_token(header) else {
        return Ok(false);
    };
    let deleted = db::query!(
        "DELETE FROM personal_access_tokens WHERE id = {id} AND token = {hash}"
    )
    .update()
    .await?;
    Ok(deleted > 0)
}

pub async fn user_by_id(id: i64) -> laravel::Result<Option<PublicUser>> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        name: String,
        email: String,
    }
    let row = db::query!("SELECT id, name, email FROM users WHERE id = {id}")
        .select_one_as::<Row>()
        .await?;
    Ok(row.map(|row| PublicUser {
        id: row.id,
        name: row.name,
        email: row.email,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sanctum_token_and_hashes_the_plain_half() {
        let header = "Bearer 15|plain-token";
        let (id, hash) = split_token(header).unwrap();
        assert_eq!(id, 15);
        assert_eq!(hash, sha256_hex("plain-token"));
        assert!(split_token("no-pipe").is_none());
    }

    #[test]
    fn wildcard_and_named_abilities() {
        assert!(abilities_allow(Some("[\"*\"]"), "simulation:advance"));
        assert!(abilities_allow(Some("[\"simulation:advance\"]"), "simulation:advance"));
        assert!(!abilities_allow(Some("[\"read\"]"), "simulation:advance"));
        assert!(!abilities_allow(None, "simulation:advance"));
        assert!(!abilities_allow(Some("not-json"), "simulation:advance"));
    }

    #[test]
    fn bcrypt_accepts_hashes_this_crate_writes() {
        let hash = hash_password("correct-horse").unwrap();
        assert!(password_matches("correct-horse", &hash));
        assert!(!password_matches("wrong", &hash));
    }

    #[test]
    fn plain_token_is_forty_sanctum_characters() {
        let plain = random_plain(40);
        assert_eq!(plain.len(), 40);
        assert!(plain.chars().all(|ch| ch.is_ascii_alphanumeric()));
    }
}
