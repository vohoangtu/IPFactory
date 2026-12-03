use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct ModelRow {
    id: i64,
    provider: String,
    model_name: String,
    display_name: String,
    is_active: i32,
    #[db(json)]
    metadata: Option<Value>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

pub async fn list_models() -> laravel::Result<Vec<Value>> {
    let rows = select_all().await?;
    Ok(rows.into_iter().map(model_json).collect())
}

pub async fn show_model(id: i64) -> laravel::Result<Option<Value>> {
    Ok(load(id).await?.map(model_json))
}

pub async fn store_model(body: &Value) -> laravel::Result<Result<Value, &'static str>> {
    let Some(provider) = required(body, "provider") else {
        return Ok(Err("The provider field is required."));
    };
    let Some(model_name) = required(body, "model_name") else {
        return Ok(Err("The model name field is required."));
    };
    let Some(display_name) = required(body, "display_name") else {
        return Ok(Err("The display name field is required."));
    };
    if name_taken(&model_name, None).await? {
        return Ok(Err("The model name has already been taken."));
    }
    let is_active = body.get("is_active").and_then(Value::as_bool).unwrap_or(true);
    let metadata = metadata_text(body);
    let created = db::query!(
        "INSERT INTO ai_provider_models
            (provider, model_name, display_name, is_active, metadata, created_at, updated_at)
         VALUES
            ({provider}, {model_name}, {display_name}, {is_active}, {metadata}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id, provider, model_name, display_name, is_active::int AS is_active, metadata,
                   created_at::text AS created_at, updated_at::text AS updated_at"
    )
    .select_one_as::<ModelRow>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(Ok(model_json(created)))
}

pub async fn update_model(id: i64, body: &Value) -> laravel::Result<Result<Option<Value>, &'static str>> {
    let Some(current) = load(id).await? else {
        return Ok(Ok(None));
    };
    let provider = required(body, "provider").unwrap_or(current.provider);
    let model_name = required(body, "model_name").unwrap_or(current.model_name);
    let display_name = required(body, "display_name").unwrap_or(current.display_name);
    if name_taken(&model_name, Some(id)).await? {
        return Ok(Err("The model name has already been taken."));
    }
    let is_active = body
        .get("is_active")
        .and_then(Value::as_bool)
        .unwrap_or(current.is_active != 0);
    let metadata = if body.get("metadata").is_some() {
        metadata_text(body)
    } else {
        current.metadata.map(|value| value.to_string()).unwrap_or_else(|| "null".into())
    };
    db::query!(
        "UPDATE ai_provider_models SET
            provider = {provider},
            model_name = {model_name},
            display_name = {display_name},
            is_active = {is_active},
            metadata = {metadata}::json,
            updated_at = CURRENT_TIMESTAMP
         WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(Ok(load(id).await?.map(model_json)))
}

pub async fn destroy_model(id: i64) -> laravel::Result<bool> {
    let deleted = db::query!("DELETE FROM ai_provider_models WHERE id = {id}")
        .update()
        .await?;
    Ok(deleted > 0)
}

pub async fn import_models(body: &Value) -> laravel::Result<Result<Value, &'static str>> {
    let Some(items) = body
        .get("data")
        .and_then(|data| data.get("provider_models"))
        .and_then(Value::as_array)
    else {
        return Ok(Err("The data field is required."));
    };
    if body.get("data").and_then(|data| data.get("version")).and_then(Value::as_str).is_none() {
        return Ok(Err("The version field is required."));
    }
    let mut count = 0i64;
    for item in items {
        let Some(provider) = required(item, "provider") else {
            continue;
        };
        let Some(model_name) = required(item, "model_name") else {
            continue;
        };
        let Some(display_name) = required(item, "display_name") else {
            continue;
        };
        let is_active = item.get("is_active").and_then(Value::as_bool).unwrap_or(true);
        let metadata = match item.get("metadata") {
            Some(Value::Object(_)) | Some(Value::Array(_)) => item["metadata"].to_string(),
            _ => "null".into(),
        };
        db::query!(
            "INSERT INTO ai_provider_models
                (provider, model_name, display_name, is_active, metadata, created_at, updated_at)
             VALUES
                ({provider}, {model_name}, {display_name}, {is_active}, {metadata}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT (model_name) DO UPDATE SET
                provider = EXCLUDED.provider,
                display_name = EXCLUDED.display_name,
                is_active = EXCLUDED.is_active,
                metadata = EXCLUDED.metadata,
                updated_at = CURRENT_TIMESTAMP"
        )
        .insert()
        .await?;
        count += 1;
    }
    Ok(Ok(json!({"message": "Imported successfully", "count": count})))
}

pub async fn export_models() -> laravel::Result<Value> {
    Ok(json!({
        "version": "1.0",
        "provider_models": list_models().await?,
    }))
}

async fn select_all() -> laravel::Result<Vec<ModelRow>> {
    db::query!(
        "SELECT id, provider, model_name, display_name, is_active::int AS is_active, metadata,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_provider_models
         ORDER BY id"
    )
    .select_as::<ModelRow>()
    .await
}

async fn load(id: i64) -> laravel::Result<Option<ModelRow>> {
    db::query!(
        "SELECT id, provider, model_name, display_name, is_active::int AS is_active, metadata,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_provider_models WHERE id = {id}"
    )
    .select_one_as::<ModelRow>()
    .await
}

async fn name_taken(model_name: &str, except: Option<i64>) -> laravel::Result<bool> {
    #[derive(FromRow)]
    struct IdRow {
        id: i64,
    }
    let row = db::query!("SELECT id FROM ai_provider_models WHERE model_name = {model_name}")
        .select_one_as::<IdRow>()
        .await?;
    Ok(row.is_some_and(|row| except != Some(row.id)))
}

fn model_json(row: ModelRow) -> Value {
    json!({
        "id": row.id,
        "provider": row.provider,
        "model_name": row.model_name,
        "display_name": row.display_name,
        "is_active": row.is_active != 0,
        "metadata": row.metadata,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}

fn required(body: &Value, key: &str) -> Option<String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn metadata_text(body: &Value) -> String {
    match body.get("metadata") {
        Some(Value::Object(_)) | Some(Value::Array(_)) => body["metadata"].to_string(),
        _ => "null".into(),
    }
}
