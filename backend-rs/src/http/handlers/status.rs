use laravel::db::{self, FromRow};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::{json, Value};

pub async fn service_status() -> laravel::Result<Json<Value>> {
    let database = check_database().await;
    let redis = json!({"status": "error", "error": "unreachable", "circuit_breaker": "closed"});
    let engine = check_url(
        &std::env::var("ENGINE_HTTP_URL").unwrap_or_else(|_| "http://engine:50052".into()),
        "/health",
    )
    .await;
    let loom = check_url(
        &std::env::var("LOOM_URL").unwrap_or_else(|_| "http://narrative_loom:8001".into()),
        "/health",
    )
    .await;
    let social = check_url(
        &std::env::var("SOCIAL_ENGINE_URL").unwrap_or_else(|_| "http://social_engine:5001".into()),
        "/health",
    )
    .await;
    let services = json!({
        "database": database,
        "redis": redis,
        "engine": engine,
        "narrative_loom": loom,
        "social_engine": social,
    });
    let overall = if services.as_object().unwrap().values().all(|check| check["status"] == "ok") {
        "healthy"
    } else {
        "degraded"
    };
    Ok(Json(json!({
        "overall": overall,
        "services": services,
        "checked_at": utc_now(),
    })))
}

fn utc_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("{secs}")
}

async fn check_database() -> Value {
    #[derive(FromRow)]
    struct Row {
        ok: i32,
    }
    let started = std::time::Instant::now();
    match db::query!("SELECT 1::int AS ok").select_one_as::<Row>().await {
        Ok(row) => {
            let _ = row.map(|row| row.ok);
            json!({"status": "ok", "latency_ms": elapsed_ms(started)})
        }
        Err(error) => json!({"status": "error", "error": error.to_string()}),
    }
}

async fn check_url(base: &str, path: &str) -> Value {
    if base.is_empty() {
        return json!({"status": "error", "error": "unreachable", "circuit_breaker": "closed"});
    }
    let started = std::time::Instant::now();
    let url = format!("{}{path}", base.trim_end_matches('/'));
    match laravel::http::client::get(url).timeout(2.seconds()).send().await {
        Ok(response) if response.successful() => json!({
            "status": "ok",
            "latency_ms": elapsed_ms(started),
            "circuit_breaker": "closed",
        }),
        Ok(response) => json!({
            "status": "error",
            "http_status": response.status().as_u16(),
            "circuit_breaker": "closed",
        }),
        Err(_) => json!({"status": "error", "error": "unreachable", "circuit_breaker": "closed"}),
    }
}

fn elapsed_ms(started: std::time::Instant) -> f64 {
    (started.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0
}

pub async fn loom_status() -> Response {
    let base = std::env::var("LOOM_URL").unwrap_or_else(|_| "http://narrative_loom:8001".into());
    let root = laravel::http::client::get(format!("{}/", base.trim_end_matches('/')))
        .timeout(2.seconds())
        .send()
        .await;
    let Ok(health) = root else {
        return Json(json!({
            "status": "error",
            "message": "Failed to connect to narrative_loom",
            "agents": [],
        }))
        .into_response()
        .with_status(StatusCode::SERVICE_UNAVAILABLE);
    };
    if !health.successful() {
        return Json(json!({
            "status": "offline",
            "message": "NarrativeLoom service is unreachable.",
            "agents": [],
        }))
        .into_response();
    }
    let config = laravel::http::client::get(format!("{}/config", base.trim_end_matches('/')))
        .timeout(3.seconds())
        .send()
        .await;
    let Ok(config) = config else {
        return Json(json!({
            "status": "degraded",
            "message": "Service is up but config is unreachable.",
            "agents": [],
        }))
        .into_response();
    };
    if !config.successful() {
        return Json(json!({
            "status": "degraded",
            "message": "Service is up but config is unreachable.",
            "agents": [],
        }))
        .into_response();
    }
    let data: Value = config.json().unwrap_or(Value::Null);
    let version: Value = health.json().unwrap_or(Value::Null);
    Json(json!({
        "status": "online",
        "agents": data.get("agents").cloned().unwrap_or_else(|| json!([])),
        "providers": data.get("providers").cloned().unwrap_or_else(|| json!([])),
        "version": version.get("version").cloned().unwrap_or_else(|| json!("unknown")),
    }))
    .into_response()
}
