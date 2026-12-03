//! Chọn key trong pool cho Loom và probe diagnostics.
//! Không gọi nhà cung cấp khi pool không có key dùng được.

use laravel::db::{self, FromRow};
use laravel::time::ToSpan;
use serde_json::{json, Value};

use super::value::decode;

#[derive(FromRow)]
struct PoolKey {
    id: i64,
    provider: String,
    tier: String,
    key_encrypted: String,
    #[db(json)]
    metadata: Option<Value>,
}

const DEFAULT_URLS: &[(&str, &str)] = &[
    ("zai", "https://api.z.ai/api/paas/v4/chat/completions"),
    ("openai", "https://api.openai.com/v1/chat/completions"),
    ("gemini", "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"),
    ("local", "http://host.docker.internal:11434/v1/chat/completions"),
    ("openrouter", "https://openrouter.ai/api/v1/chat/completions"),
    ("qwen", "https://dashscope.aliyuncs.com/compatible-mode/v1"),
];

const DEFAULT_MODELS: &[(&str, &str)] = &[
    ("zai", "GLM-4.5-Flash"),
    ("openai", "gpt-4o"),
    ("gemini", "gemini-1.5-flash"),
    ("local", "qwen2.5:7b"),
    ("openrouter", "google/gemini-2.0-flash-001"),
    ("qwen", "qwen-max"),
];

pub fn loom_secret_ok(provided: &str) -> Result<(), u16> {
    let expected = std::env::var("LOOM_SHARED_SECRET").unwrap_or_default();
    if expected.is_empty() {
        return Err(503);
    }
    let provided = provided.as_bytes();
    let expected = expected.as_bytes();
    let mut mismatch = provided.len() ^ expected.len();
    let len = provided.len().max(expected.len());
    for index in 0..len {
        let left = provided.get(index).copied().unwrap_or(0);
        let right = expected.get(index).copied().unwrap_or(0);
        mismatch |= usize::from(left ^ right);
    }
    if mismatch == 0 { Ok(()) } else { Err(401) }
}

pub async fn loom_key(body: &Value) -> laravel::Result<Result<Value, u16>> {
    let mut provider = body.get("provider").and_then(Value::as_str).unwrap_or("").to_string();
    let mut model = body.get("model").and_then(Value::as_str).unwrap_or("").to_string();
    let tier = body.get("tier").and_then(Value::as_str).unwrap_or("any");
    if let Some(agent) = body.get("agent_id").and_then(Value::as_str).filter(|agent| !agent.is_empty()) {
        let key = format!("loom_agents.{agent}");
        if let Some(raw) = db::query!("SELECT value FROM ai_settings WHERE key = {key}")
            .select_one_as::<SettingValue>()
            .await?
            .and_then(|row| row.value)
        {
            let config = decode(Some(&raw));
            if provider.is_empty() {
                provider = config.get("provider").and_then(Value::as_str).unwrap_or("").to_string();
            }
            if model.is_empty() {
                model = config.get("model").and_then(Value::as_str).unwrap_or("").to_string();
            }
        }
    }
    let tier_filter = if tier == "any" { "" } else { tier };
    let Some(key) = pick_key(&provider, tier_filter, &model).await? else {
        return Ok(Err(503));
    };
    let api_key = decrypt_or_raw(&key.key_encrypted);
    let resolved_model = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("model"))
        .and_then(Value::as_str)
        .filter(|model| !model.is_empty())
        .map(str::to_string)
        .or_else(|| {
            if model.is_empty() {
                DEFAULT_MODELS.iter().find(|(name, _)| *name == key.provider).map(|(_, model)| (*model).to_string())
            } else {
                Some(model)
            }
        });
    let base_url = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("url"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| DEFAULT_URLS.iter().find(|(name, _)| *name == key.provider).map(|(_, url)| (*url).to_string()));
    Ok(Ok(json!({
        "provider": key.provider,
        "model": resolved_model,
        "api_key": api_key,
        "base_url": base_url,
        "tier": key.tier,
        "key_entry_id": key.id,
    })))
}

pub async fn chat(messages: &Value) -> laravel::Result<Result<Value, &'static str>> {
    let Some(key) = pick_key("", "", "").await? else {
        return Ok(Err("AI Key Pool exhausted"));
    };
    let api_key = decrypt_or_raw(&key.key_encrypted);
    let url = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("url"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| DEFAULT_URLS.iter().find(|(name, _)| *name == key.provider).map(|(_, url)| (*url).to_string()))
        .unwrap_or_default();
    let model = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("model"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| DEFAULT_MODELS.iter().find(|(name, _)| *name == key.provider).map(|(_, model)| *model).unwrap_or(""));
    let request = json!({"model": model, "messages": messages, "temperature": 0.7});
    let sent = laravel::http::client::post(&url)
        .header("authorization", format!("Bearer {api_key}"))
        .json(&request)
        .timeout(20.seconds())
        .send()
        .await;
    let Ok(response) = sent else {
        return Ok(Err("provider unreachable"));
    };
    if !response.successful() {
        return Ok(Err("provider status"));
    }
    let body: Value = response.json().unwrap_or(Value::Null);
    let text = body.pointer("/choices/0/message/content").and_then(Value::as_str).unwrap_or("").to_string();
    Ok(Ok(json!({"provider": key.provider, "model": model, "response": text})))
}

pub async fn diagnose(driver: &str, prompt: &str) -> laravel::Result<Result<Value, Value>> {
    let started = std::time::Instant::now();
    let provider = if driver == "pool" { "" } else { driver };
    let Some(key) = pick_key(provider, "", "").await? else {
        return Ok(Err(error_body(driver, prompt, started, "AI Key Pool exhausted")));
    };
    let api_key = decrypt_or_raw(&key.key_encrypted);
    let url = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("url"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| DEFAULT_URLS.iter().find(|(name, _)| *name == key.provider).map(|(_, url)| (*url).to_string()))
        .unwrap_or_default();
    let model = key
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("model"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| DEFAULT_MODELS.iter().find(|(name, _)| *name == key.provider).map(|(_, model)| *model).unwrap_or(""));
    let request = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": "You are a WorldOS diagnostics probe. Reply briefly with runtime readiness and any blocking issue."},
            {"role": "user", "content": prompt}
        ]
    });
    let sent = laravel::http::client::post(&url)
        .header("authorization", format!("Bearer {api_key}"))
        .json(&request)
        .timeout(3.seconds())
        .send()
        .await;
    let Ok(response) = sent else {
        return Ok(Err(error_body(driver, prompt, started, "provider unreachable")));
    };
    if !response.successful() {
        return Ok(Err(error_body(driver, prompt, started, &format!("provider status {}", response.status()))));
    }
    let body: Value = response.json().unwrap_or(Value::Null);
    let text = body
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Ok(Ok(json!({
        "status": "success",
        "driver": driver,
        "prompt": prompt,
        "latency_ms": started.elapsed().as_millis() as u64,
        "response": text,
        "checked_at": chrono_now(),
    })))
}

fn error_body(driver: &str, prompt: &str, started: std::time::Instant, error: &str) -> Value {
    json!({
        "status": "error",
        "driver": driver,
        "prompt": prompt,
        "latency_ms": started.elapsed().as_millis() as u64,
        "error": error,
        "checked_at": chrono_now(),
    })
}

fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400) as u32;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00", tod / 3600, (tod % 3600) / 60, tod % 60)
}

fn decrypt_or_raw(stored: &str) -> String {
    laravel::crypt::decrypt_string(stored).unwrap_or_else(|_| stored.to_string())
}

async fn pick_key(provider: &str, tier: &str, model: &str) -> laravel::Result<Option<PoolKey>> {
    db::query!(
        "SELECT id, provider, tier, key_encrypted, metadata
         FROM ai_key_pool
         WHERE status = 'active'
           AND (cooldown_until IS NULL OR cooldown_until <= CURRENT_TIMESTAMP)
           AND ({provider} = '' OR provider = {provider})
           AND ({tier} = '' OR tier = {tier})
           AND ({model} = '' OR metadata->>'model' = {model} OR metadata->>'model' IS NULL OR metadata::text = '[]')
         ORDER BY CASE WHEN tier = 'free' THEN 0 ELSE 1 END, level ASC, last_used_at ASC NULLS FIRST
         LIMIT 1"
    )
    .select_one_as::<PoolKey>()
    .await
}

#[derive(FromRow)]
struct SettingValue {
    value: Option<String>,
}
