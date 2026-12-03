//! Từ chối khóa đã xuất hiện trong repo hoặc quá ngắn.
//! Biến không đặt thì chỉ bắt buộc khi `APP_ENV=production`.

const WEAK: &[&str] = &[
    "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    "secret",
    "changeme_redis",
    "changeme_centrifugo_api",
    "worldos_secret",
    "worldos_centrifugo_hmac_secret_key_32bytes_min",
    "worldos-loom-shared-secret-change-me",
];

pub fn check() -> Result<(), String> {
    let production = std::env::var("APP_ENV").ok().as_deref() == Some("production");
    check_secret("APP_KEY", 16, production)?;
    check_secret("CENTRIFUGO_SECRET", 32, production)?;
    if production {
        check_secret("CENTRIFUGO_API_KEY", 16, true)?;
        check_secret("LOOM_SHARED_SECRET", 16, true)?;
    }
    Ok(())
}

fn check_secret(name: &str, min_len: usize, required: bool) -> Result<(), String> {
    match std::env::var(name) {
        Ok(value) => {
            if weak(&value, min_len) {
                Err(format!("{name} is missing, too short, or a known default"))
            } else {
                Ok(())
            }
        }
        Err(_) if required => Err(format!("{name} is required in production")),
        Err(_) => Ok(()),
    }
}

fn weak(value: &str, min_len: usize) -> bool {
    let value = value.trim();
    if value.len() < min_len || WEAK.iter().any(|item| *item == value) {
        return true;
    }
    let raw = value.strip_prefix("base64:").unwrap_or(value);
    raw.len() >= 8 && raw.bytes().all(|byte| byte == raw.as_bytes()[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_defaults_are_weak() {
        assert!(weak("base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", 16));
        assert!(weak("worldos_centrifugo_hmac_secret_key_32bytes_min", 32));
        assert!(!weak("a-real-secret-value-that-is-long-enough", 16));
    }
}
