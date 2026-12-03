//! Kiểm tra token Sanctum đã lưu bởi Laravel PHP.
//!
//! Chuỗi client là `{id}|{plain}`. Cột `personal_access_tokens.token` là SHA-256 hex của `plain`.
//! Đây là lát cắt đủ để không mở `POST /simulation/advance` ra ngoài khi Nginx chuyển route sang Rust.
//! Session, ability, và expiry đầy đủ vẫn ở PHP cho đến phase auth.

use laravel::db::{self, col};
use sha2::{Digest, Sha256};

pub fn sha256_hex(plain: &str) -> String {
    let digest = Sha256::digest(plain.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn split_token(header: &str) -> Option<(i64, String)> {
    let value = header.trim().strip_prefix("Bearer ").unwrap_or(header.trim());
    let (id, plain) = value.split_once('|')?;
    let id: i64 = id.parse().ok()?;
    if plain.is_empty() {
        return None;
    }
    Some((id, sha256_hex(plain)))
}

pub async fn sanctum_token_matches(header: &str) -> laravel::Result<bool> {
    let Some((id, hash)) = split_token(header) else {
        return Ok(false);
    };
    let found = db::table("personal_access_tokens")
        .filter(col("id").eq(id) & col("token").eq(hash))
        .exists()
        .await?;
    Ok(found)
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
}
