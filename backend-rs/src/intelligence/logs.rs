use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct LogRow {
    id: i64,
    feature: String,
    driver: String,
    model: Option<String>,
    #[db(json)]
    input: Option<Value>,
    #[db(json)]
    output: Option<Value>,
    latency_ms: Option<i32>,
    status: String,
    error_message: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[derive(FromRow)]
struct CountRow {
    total: i64,
}

#[derive(FromRow)]
struct NamedCount {
    name: String,
    count: i64,
}

pub struct LogPage {
    pub data: Vec<Value>,
    pub current_page: i64,
    pub last_page: i64,
    pub total: i64,
    pub per_page: i64,
}

pub async fn list_logs(
    feature: &str,
    driver: &str,
    model: &str,
    status: &str,
    search: &str,
    page: i64,
    limit: i64,
) -> laravel::Result<LogPage> {
    let pattern = format!("%{}%", escape_like(search));
    let total = db::query!(
        "SELECT COUNT(*)::bigint AS total FROM ai_logs
         WHERE ({feature} = '' OR feature = {feature})
           AND ({driver} = '' OR driver = {driver})
           AND ({model} = '' OR model = {model})
           AND ({status} = '' OR status = {status})
           AND (
                {search} = ''
                OR feature ILIKE {pattern}
                OR driver ILIKE {pattern}
                OR COALESCE(model, '') ILIKE {pattern}
                OR COALESCE(error_message, '') ILIKE {pattern}
           )"
    )
    .select_one_as::<CountRow>()
    .await?
    .map(|row| row.total)
    .unwrap_or(0);
    let page = page.max(1);
    let limit = limit.clamp(1, 100);
    let last_page = (total + limit - 1) / limit;
    let last_page = last_page.max(1);
    let offset = (page - 1) * limit;
    let rows = db::query!(
        "SELECT id, feature, driver, model, input, output, latency_ms, status, error_message,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_logs
         WHERE ({feature} = '' OR feature = {feature})
           AND ({driver} = '' OR driver = {driver})
           AND ({model} = '' OR model = {model})
           AND ({status} = '' OR status = {status})
           AND (
                {search} = ''
                OR feature ILIKE {pattern}
                OR driver ILIKE {pattern}
                OR COALESCE(model, '') ILIKE {pattern}
                OR COALESCE(error_message, '') ILIKE {pattern}
           )
         ORDER BY created_at DESC NULLS LAST, id DESC
         LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<LogRow>()
    .await?;
    Ok(LogPage {
        data: rows.into_iter().map(log_json).collect(),
        current_page: page,
        last_page,
        total,
        per_page: limit,
    })
}

pub async fn show_log(id: i64) -> laravel::Result<Option<Value>> {
    let row = db::query!(
        "SELECT id, feature, driver, model, input, output, latency_ms, status, error_message,
                created_at::text AS created_at, updated_at::text AS updated_at
         FROM ai_logs WHERE id = {id}"
    )
    .select_one_as::<LogRow>()
    .await?;
    Ok(row.map(log_json))
}

pub async fn log_stats() -> laravel::Result<Value> {
    let total = db::query!("SELECT COUNT(*)::bigint AS total FROM ai_logs")
        .select_one_as::<CountRow>()
        .await?
        .map(|row| row.total)
        .unwrap_or(0);
    let success = db::query!(
        "SELECT COUNT(*)::bigint AS total FROM ai_logs WHERE status = 'success'"
    )
    .select_one_as::<CountRow>()
    .await?
    .map(|row| row.total)
    .unwrap_or(0);
    #[derive(FromRow)]
    struct AvgRow {
        avg_latency: Option<i64>,
    }
    let avg = db::query!(
        "SELECT ROUND(AVG(latency_ms))::bigint AS avg_latency FROM ai_logs WHERE status = 'success'"
    )
    .select_one_as::<AvgRow>()
    .await?
    .and_then(|row| row.avg_latency)
    .unwrap_or(0);
    let providers = db::query!(
        "SELECT driver AS name, COUNT(*)::bigint AS count FROM ai_logs GROUP BY driver ORDER BY driver"
    )
    .select_as::<NamedCount>()
    .await?;
    let models = db::query!(
        "SELECT model AS name, COUNT(*)::bigint AS count FROM ai_logs
         WHERE model IS NOT NULL
         GROUP BY model
         ORDER BY COUNT(*) DESC, model
         LIMIT 5"
    )
    .select_as::<NamedCount>()
    .await?;
    let success_rate = if total == 0 {
        0.0
    } else {
        ((success * 1000 + total / 2) / total) as f64 / 10.0
    };
    Ok(json!({
        "total_requests": total,
        "success_rate": success_rate,
        "avg_latency": avg,
        "providers": providers.into_iter().map(|row| json!({"name": row.name, "count": row.count})).collect::<Vec<_>>(),
        "models": models.into_iter().map(|row| json!({"name": row.name, "count": row.count})).collect::<Vec<_>>(),
    }))
}

pub async fn clear_logs() -> laravel::Result<()> {
    db::query!("DELETE FROM ai_logs").update().await?;
    Ok(())
}

fn log_json(row: LogRow) -> Value {
    json!({
        "id": row.id,
        "feature": row.feature,
        "driver": row.driver,
        "model": row.model,
        "input": row.input,
        "output": row.output,
        "latency_ms": row.latency_ms,
        "status": row.status,
        "error_message": row.error_message,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}
