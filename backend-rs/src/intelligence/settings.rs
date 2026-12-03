use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use super::value::{decode, encode, infer_group, mask, restore};

#[derive(FromRow)]
struct SettingRow {
    id: i64,
    key: String,
    value: Option<String>,
    group: String,
    description: Option<String>,
    is_secret: i32,
    created_at: Option<String>,
    updated_at: Option<String>,
}

pub async fn list_settings() -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, key, value, \"group\", description, is_secret::int AS is_secret,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_settings
         WHERE key NOT LIKE 'drivers.%'
         ORDER BY id"
    )
    .select_as::<SettingRow>()
    .await?;
    Ok(rows.into_iter().map(setting_json).collect())
}

pub async fn list_loom_agents() -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, key, value, \"group\", description, is_secret::int AS is_secret,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_settings
         WHERE key LIKE 'loom_agents.%'
         ORDER BY id"
    )
    .select_as::<SettingRow>()
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let agent_name = row.key.trim_start_matches("loom_agents.").to_string();
            let mut body = setting_json(row);
            body["agent_name"] = json!(agent_name);
            body
        })
        .collect())
}

pub fn driver_names() -> Vec<&'static str> {
    vec!["pool", "zai", "openai", "gemini", "local", "openrouter", "qwen"]
}

pub async fn update_setting(body: &Value) -> laravel::Result<Result<(), &'static str>> {
    let Some(key) = body.get("key").and_then(Value::as_str).map(str::trim).filter(|key| !key.is_empty()) else {
        return Ok(Err("The key field is required."));
    };
    let key = key.to_string();
    if key.starts_with("drivers.") {
        return Ok(Err(
            "Legacy fixed driver credentials are disabled. Please manage providers through AI Key Pool.",
        ));
    }
    let existing = db::query!(
        "SELECT id, key, value, \"group\", description, is_secret::int AS is_secret,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_settings WHERE key = {key}"
    )
    .select_one_as::<SettingRow>()
    .await?;
    let mut incoming = body.get("value").cloned().unwrap_or(Value::Null);
    if key == "use_pool" {
        incoming = Value::Bool(true);
    }
    let treat_secret = body
        .get("is_secret")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| existing.as_ref().is_some_and(|row| row.is_secret != 0));
    if existing.is_some() && treat_secret {
        incoming = restore(&incoming, existing.as_ref().and_then(|row| row.value.as_deref()));
    }
    let group = body
        .get("group")
        .and_then(Value::as_str)
        .filter(|group| !group.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| infer_group(&key).to_string());
    let description = body.get("description").and_then(Value::as_str).map(str::to_string);
    let stored = encode(&incoming);
    let secret_flag = if treat_secret { 1 } else { 0 };
    db::query!(
        "INSERT INTO ai_settings (key, value, \"group\", description, is_secret, created_at, updated_at)
         VALUES ({key}, {stored}, {group}, {description}, {secret_flag} = 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         ON CONFLICT (key) DO UPDATE SET
            value = EXCLUDED.value,
            \"group\" = EXCLUDED.\"group\",
            description = EXCLUDED.description,
            is_secret = EXCLUDED.is_secret,
            updated_at = CURRENT_TIMESTAMP"
    )
    .insert()
    .await?;
    db::query!("DELETE FROM ai_settings WHERE key LIKE 'drivers.%'")
        .update()
        .await?;
    Ok(Ok(()))
}

fn setting_json(row: SettingRow) -> Value {
    let mut decoded = decode(row.value.as_deref());
    if row.is_secret != 0 && !decoded.is_null() && decoded != json!("") {
        decoded = mask(&decoded);
    }
    json!({
        "id": row.id,
        "key": row.key,
        "value": decoded,
        "group": row.group,
        "description": row.description,
        "is_secret": row.is_secret != 0,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}
