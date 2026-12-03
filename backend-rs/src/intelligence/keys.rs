use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct KeyRow {
    id: i64,
    provider: String,
    label: Option<String>,
    key_encrypted: String,
    model_group: Option<String>,
    tier: String,
    level: i32,
    is_free: i32,
    usage_count: i32,
    status: String,
    last_used_at: Option<String>,
    cooldown_until: Option<String>,
    #[db(json)]
    metadata: Option<Value>,
}

pub fn preview(stored: &str) -> String {
    let mut value = stored.to_string();
    if looks_encrypted(stored) {
        if let Ok(plain) = laravel::crypt::decrypt_string(stored) {
            value = plain;
        }
    }
    let suffix = if value.len() >= 4 {
        &value[value.len() - 4..]
    } else {
        value.as_str()
    };
    format!("********{suffix}")
}

fn looks_encrypted(value: &str) -> bool {
    let Ok(decoded) = base64_decode(value) else {
        return false;
    };
    let Ok(payload) = serde_json::from_slice::<Value>(&decoded) else {
        return false;
    };
    payload.get("iv").and_then(Value::as_str).is_some()
        && payload.get("value").and_then(Value::as_str).is_some()
        && payload.get("mac").and_then(Value::as_str).is_some()
}

fn base64_decode(value: &str) -> Result<Vec<u8>, ()> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    }
    let bytes = value.trim().trim_end_matches('=').as_bytes();
    if bytes.is_empty() || bytes.len() % 4 == 1 {
        return Err(());
    }
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in bytes {
        let Some(part) = val(*byte) else {
            return Err(());
        };
        buffer = (buffer << 6) | u32::from(part);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

pub async fn list_keys() -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, provider, label, key_encrypted, model_group, tier, level,
                is_free::int AS is_free, usage_count, status,
                last_used_at::text AS last_used_at, cooldown_until::text AS cooldown_until,
                metadata
         FROM ai_key_pool
         ORDER BY id DESC"
    )
    .select_as::<KeyRow>()
    .await?;
    Ok(rows.into_iter().map(key_json).collect())
}

pub async fn show_key(id: i64) -> laravel::Result<Option<Value>> {
    let row = load_key(id).await?;
    Ok(row.map(key_json))
}

pub async fn store_key(body: &Value) -> laravel::Result<Result<Value, &'static str>> {
    let Some(provider) = text(body, "provider") else {
        return Ok(Err("The provider field is required."));
    };
    let Some(label) = text(body, "label") else {
        return Ok(Err("The label field is required."));
    };
    let Some(secret) = text(body, "key") else {
        return Ok(Err("The key field is required."));
    };
    let Some(tier) = text(body, "tier").filter(|tier| *tier == "free" || *tier == "premium") else {
        return Ok(Err("The tier field is required."));
    };
    let status = text(body, "status").unwrap_or("active");
    if !matches!(status, "active" | "inactive" | "cooldown") {
        return Ok(Err("The status field is invalid."));
    }
    let level = body.get("level").and_then(Value::as_i64).unwrap_or(1);
    if level < 1 {
        return Ok(Err("The level field is invalid."));
    }
    let model_group = optional_text(body, "model_group");
    let metadata = metadata_text(body)?;
    let encrypted = laravel::crypt::encrypt_string(&secret).map_err(|_| laravel::abort(500))?;
    let is_free = tier == "free";
    let level = level as i32;
    let created = db::query!(
        "INSERT INTO ai_key_pool
            (provider, label, key_encrypted, model_group, tier, level, is_free, usage_count, status, metadata, created_at, updated_at)
         VALUES
            ({provider}, {label}, {encrypted}, {model_group}, {tier}, {level}, {is_free}, 0, {status}, {metadata}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id, provider, label, key_encrypted, model_group, tier, level,
                   is_free::int AS is_free, usage_count, status,
                   last_used_at::text AS last_used_at, cooldown_until::text AS cooldown_until,
                   metadata"
    )
    .select_one_as::<KeyRow>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(Ok(key_json(created)))
}

pub async fn update_key(id: i64, body: &Value) -> laravel::Result<Result<Option<Value>, &'static str>> {
    let Some(current) = load_key(id).await? else {
        return Ok(Ok(None));
    };
    let provider = text(body, "provider").unwrap_or(current.provider.as_str()).to_string();
    let label = text(body, "label").unwrap_or(current.label.as_deref().unwrap_or("")).to_string();
    let tier = text(body, "tier").unwrap_or(current.tier.as_str()).to_string();
    if tier != "free" && tier != "premium" {
        return Ok(Err("The tier field is invalid."));
    }
    let status = text(body, "status").unwrap_or(current.status.as_str()).to_string();
    if !matches!(status.as_str(), "active" | "inactive" | "cooldown") {
        return Ok(Err("The status field is invalid."));
    }
    let level = body.get("level").and_then(Value::as_i64).unwrap_or(i64::from(current.level));
    if level < 1 {
        return Ok(Err("The level field is invalid."));
    }
    let model_group = if body.get("model_group").is_some() {
        optional_text(body, "model_group")
    } else {
        current.model_group.clone()
    };
    let metadata = if body.get("metadata").is_some() {
        metadata_text(body)?
    } else {
        current.metadata.as_ref().map(|value| value.to_string()).unwrap_or_else(|| "null".into())
    };
    let encrypted = if let Some(secret) = text(body, "key") {
        laravel::crypt::encrypt_string(secret).map_err(|_| laravel::abort(500))?
    } else {
        current.key_encrypted.clone()
    };
    let is_free = tier == "free";
    let level = level as i32;
    let clear_cooldown = status != "cooldown";
    db::query!(
        "UPDATE ai_key_pool SET
            provider = {provider},
            label = {label},
            key_encrypted = {encrypted},
            model_group = {model_group},
            tier = {tier},
            level = {level},
            is_free = {is_free},
            status = {status},
            metadata = {metadata}::json,
            cooldown_until = CASE WHEN {clear_cooldown} THEN NULL ELSE cooldown_until END,
            updated_at = CURRENT_TIMESTAMP
         WHERE id = {id}"
    )
    .update()
    .await?;
    let row = load_key(id).await?;
    Ok(Ok(row.map(key_json)))
}

pub async fn destroy_key(id: i64) -> laravel::Result<bool> {
    let deleted = db::query!("DELETE FROM ai_key_pool WHERE id = {id}").update().await?;
    Ok(deleted > 0)
}

async fn load_key(id: i64) -> laravel::Result<Option<KeyRow>> {
    db::query!(
        "SELECT id, provider, label, key_encrypted, model_group, tier, level,
                is_free::int AS is_free, usage_count, status,
                last_used_at::text AS last_used_at, cooldown_until::text AS cooldown_until,
                metadata
         FROM ai_key_pool WHERE id = {id}"
    )
    .select_one_as::<KeyRow>()
    .await
}

fn key_json(row: KeyRow) -> Value {
    json!({
        "id": row.id,
        "provider": row.provider,
        "label": row.label,
        "model_group": row.model_group,
        "tier": row.tier,
        "level": row.level,
        "is_free": row.is_free != 0,
        "usage_count": row.usage_count,
        "status": row.status,
        "last_used_at": row.last_used_at,
        "cooldown_until": row.cooldown_until,
        "metadata": row.metadata.unwrap_or_else(|| json!({})),
        "key_preview": preview(&row.key_encrypted),
    })
}

fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str).map(str::trim).filter(|value| !value.is_empty())
}

fn optional_text(body: &Value, key: &str) -> Option<String> {
    match body.get(key) {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(value.trim().to_string()),
        Some(other) => Some(other.to_string()),
    }
}

fn metadata_text(body: &Value) -> laravel::Result<String> {
    match body.get("metadata") {
        None | Some(Value::Null) => Ok("null".into()),
        Some(Value::Object(_)) | Some(Value::Array(_)) => Ok(body["metadata"].to_string()),
        _ => Err(laravel::abort(422)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaintext_preview_keeps_the_last_four_characters() {
        assert_eq!(preview("sk-live-1234"), "********1234");
        assert_eq!(preview("ab"), "********ab");
    }
}
