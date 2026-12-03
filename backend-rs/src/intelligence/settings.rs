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

const SIMULATION_GROUPS: &[&str] = &["general", "physics", "simulation", "psychology", "entropy"];

pub async fn grouped_simulation() -> laravel::Result<Value> {
    let rows = db::query!(
        "SELECT id, key, value, \"group\", description, is_secret::int AS is_secret,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_settings
         WHERE \"group\" IN ('general', 'physics', 'simulation', 'psychology', 'entropy')
         ORDER BY id"
    )
    .select_as::<SettingRow>()
    .await?;
    let mut grouped = serde_json::Map::new();
    for group in SIMULATION_GROUPS {
        grouped.insert((*group).to_string(), Value::Array(Vec::new()));
    }
    for row in rows {
        let group = row.group.clone();
        let bucket = grouped.entry(group).or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(items) = bucket {
            items.push(setting_json(row));
        }
    }
    Ok(Value::Object(grouped))
}

pub async fn update_simulation(body: &Value) -> laravel::Result<Result<(), &'static str>> {
    let Some(items) = body.get("settings").and_then(Value::as_array) else {
        return Ok(Err("The settings field is required."));
    };
    for item in items {
        let Some(key) = item.get("key").and_then(Value::as_str).map(str::trim).filter(|key| !key.is_empty()) else {
            return Ok(Err("The key field is required."));
        };
        let Some(group) = item.get("group").and_then(Value::as_str).map(str::trim).filter(|group| !group.is_empty()) else {
            return Ok(Err("The group field is required."));
        };
        if !item.get("value").is_some() {
            return Ok(Err("The value field is required."));
        }
        let key = key.to_string();
        let group = group.to_string();
        let stored = encode(item.get("value").unwrap_or(&Value::Null));
        let description = item.get("description").and_then(Value::as_str).map(str::to_string);
        db::query!(
            "INSERT INTO ai_settings (key, value, \"group\", description, is_secret, created_at, updated_at)
             VALUES ({key}, {stored}, {group}, {description}, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT (key) DO UPDATE SET
                value = EXCLUDED.value,
                \"group\" = EXCLUDED.\"group\",
                description = EXCLUDED.description,
                updated_at = CURRENT_TIMESTAMP"
        )
        .insert()
        .await?;
    }
    Ok(Ok(()))
}

pub async fn reset_simulation(group: Option<&str>) -> laravel::Result<()> {
    let group = group.unwrap_or("");
    db::query!(
        "DELETE FROM ai_settings
         WHERE \"group\" IN ('general', 'physics', 'simulation', 'psychology', 'entropy')
           AND ({group} = '' OR \"group\" = {group})"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn import_pool_defaults() -> laravel::Result<()> {
    upsert_plain("default", &Value::String("pool".into()), "general", Some("Điểm vào mặc định cho AI Pool")).await?;
    upsert_plain("use_pool", &Value::Bool(true), "general", Some("Luôn bật AI key pool")).await?;
    for feature in ["analytical", "narrative", "lab", "decision", "general"] {
        let key = format!("features.{feature}");
        let description = format!("Hệ thống mapping cho {feature}");
        upsert_plain(&key, &Value::String("zai".into()), "feature", Some(&description)).await?;
    }
    db::query!("DELETE FROM ai_settings WHERE key LIKE 'drivers.%'").update().await?;
    Ok(())
}

pub async fn import_loom_agents() -> laravel::Result<Result<(), &'static str>> {
    let Ok(config) = serde_json::from_str::<Value>(include_str!("../../resources/agent_routing.json")) else {
        return Ok(Err("Không thể đọc file JSON"));
    };
    let Some(map) = config.as_object() else {
        return Ok(Err("Không thể đọc file JSON"));
    };
    for (agent, value) in map {
        let key = format!("loom_agents.{agent}");
        let description = format!("Cấu hình AI cho Loom agent: {agent}");
        upsert_plain(&key, value, "loom_agents", Some(&description)).await?;
    }
    Ok(Ok(()))
}

async fn upsert_plain(key: &str, value: &Value, group: &str, description: Option<&str>) -> laravel::Result<()> {
    let stored = encode(value);
    let description = description.map(str::to_string);
    let group = group.to_string();
    let key = key.to_string();
    db::query!(
        "INSERT INTO ai_settings (key, value, \"group\", description, is_secret, created_at, updated_at)
         VALUES ({key}, {stored}, {group}, {description}, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         ON CONFLICT (key) DO UPDATE SET
            value = EXCLUDED.value,
            \"group\" = EXCLUDED.\"group\",
            description = EXCLUDED.description,
            is_secret = false,
            updated_at = CURRENT_TIMESTAMP"
    )
    .insert()
    .await?;
    Ok(())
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
