//! JWT HS256 cho Centrifugo, cùng claim `sub`/`exp`/`iat` với `CentrifugoBroadcaster::generateToken`.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use serde_json::{json, Value};

type HmacSha256 = Hmac<Sha256>;

pub fn connection_token(sub: &str, secret: &str, now: i64, ttl: i64) -> String {
    let header = b64(&serde_json::to_vec(&json!({"typ": "JWT", "alg": "HS256"})).expect("header"));
    let payload = b64(
        &serde_json::to_vec(&json!({"sub": sub, "exp": now + ttl, "iat": now})).expect("payload"),
    );
    let signing = format!("{header}.{payload}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(signing.as_bytes());
    let signature = b64(&mac.finalize().into_bytes());
    format!("{signing}.{signature}")
}

pub fn claims(token: &str, secret: &str) -> Option<Value> {
    let mut parts = token.split('.');
    let header = parts.next()?;
    let payload = parts.next()?;
    let signature = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let signing = format!("{header}.{payload}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(signing.as_bytes());
    let expected = b64(&mac.finalize().into_bytes());
    if expected.len() != signature.len() || expected.bytes().zip(signature.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) != 0 {
        return None;
    }
    let bytes = b64_decode(payload)?;
    serde_json::from_slice(&bytes).ok()
}

fn b64(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        let n = (u32::from(data[i]) << 16) | (u32::from(data[i + 1]) << 8) | u32::from(data[i + 2]);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    let rest = data.len() - i;
    if rest == 1 {
        let n = u32::from(data[i]) << 16;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
    } else if rest == 2 {
        let n = (u32::from(data[i]) << 16) | (u32::from(data[i + 1]) << 8);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
    }
    out
}

fn b64_decode(value: &str) -> Option<Vec<u8>> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'-' | b'+' => Some(62),
            b'_' | b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in bytes {
        let part = val(*byte)?;
        buffer = (buffer << 6) | u32::from(part);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_round_trips_the_subject() {
        let token = connection_token("anonymous-abcdef01", "worldos_centrifugo_hmac_secret_key_32bytes_min", 1_700_000_000, 86_400);
        assert_eq!(token.split('.').count(), 3);
        let body = claims(&token, "worldos_centrifugo_hmac_secret_key_32bytes_min").unwrap();
        assert_eq!(body["sub"], "anonymous-abcdef01");
        assert_eq!(body["exp"], 1_700_086_400);
        assert!(claims(&token, "other-secret").is_none());
    }
}
