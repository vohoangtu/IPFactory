use laravel::axum::http::HeaderMap;
use laravel::prelude::*;
use serde_json::{json, Value};

use crate::auth;
use crate::intelligence;

fn bearer(headers: &HeaderMap) -> String {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string()
}

async fn require_token(headers: &HeaderMap) -> laravel::Result<()> {
    if auth::authenticate(&bearer(headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    Ok(())
}

async fn require_admin(headers: &HeaderMap) -> laravel::Result<()> {
    if auth::authorize(&bearer(headers), "admin").await?.is_none() {
        return Err(laravel::abort(401));
    }
    Ok(())
}

fn unprocessable(message: &str) -> Response {
    Json(json!({ "message": message }))
        .into_response()
        .with_status(StatusCode::UNPROCESSABLE_ENTITY)
}

pub async fn settings(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(Value::Array(intelligence::list_settings().await?)))
}

pub async fn drivers() -> Json<Value> {
    Json(json!(intelligence::driver_names()))
}

pub async fn loom_agents(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(Value::Array(intelligence::list_loom_agents().await?)))
}

pub async fn update_setting(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::update_setting(&body).await? {
        Ok(()) => Ok(Json(json!({ "message": "Cập nhật cấu hình AI thành công." })).into_response()),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn keys(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(Value::Array(intelligence::list_keys().await?)))
}

pub async fn show_key(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    let Some(body) = intelligence::show_key(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn store_key(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::store_key(&body).await? {
        Ok(row) => Ok(Json(row).into_response().with_status(StatusCode::CREATED)),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn update_key(headers: HeaderMap, Params(id): Params<i64>, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::update_key(id, &body).await? {
        Ok(Some(row)) => Ok(Json(row).into_response()),
        Ok(None) => Err(laravel::abort(404)),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn destroy_key(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    if !intelligence::destroy_key(id).await? {
        return Err(laravel::abort(404));
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn models(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_token(&headers).await?;
    Ok(Json(Value::Array(intelligence::list_models().await?)))
}

pub async fn show_model(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    require_token(&headers).await?;
    let Some(body) = intelligence::show_model(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn store_model(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::store_model(&body).await? {
        Ok(row) => Ok(Json(row).into_response().with_status(StatusCode::CREATED)),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn update_model(headers: HeaderMap, Params(id): Params<i64>, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::update_model(id, &body).await? {
        Ok(Some(row)) => Ok(Json(row).into_response()),
        Ok(None) => Err(laravel::abort(404)),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn destroy_model(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    if !intelligence::destroy_model(id).await? {
        return Err(laravel::abort(404));
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn import_models(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::import_models(&body).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn export_models(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(intelligence::export_models().await?))
}

#[laravel::query]
pub struct LogFilter {
    feature: Option<String>,
    driver: Option<String>,
    model: Option<String>,
    status: Option<String>,
    search: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
}

pub async fn logs(headers: HeaderMap, Query(query): Query<LogFilter>) -> laravel::Result<Json<Value>> {
    require_token(&headers).await?;
    let page = intelligence::list_logs(
        query.feature.as_deref().unwrap_or(""),
        query.driver.as_deref().unwrap_or(""),
        query.model.as_deref().unwrap_or(""),
        query.status.as_deref().unwrap_or(""),
        query.search.as_deref().unwrap_or(""),
        query.page.unwrap_or(1),
        query.limit.unwrap_or(15),
    )
    .await?;
    Ok(Json(json!({
        "data": page.data,
        "current_page": page.current_page,
        "last_page": page.last_page,
        "total": page.total,
        "per_page": page.per_page,
    })))
}

pub async fn stats(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_token(&headers).await?;
    Ok(Json(intelligence::log_stats().await?))
}

pub async fn show_log(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    require_token(&headers).await?;
    let Some(body) = intelligence::show_log(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn clear_logs(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    intelligence::clear_logs().await?;
    Ok(Json(json!({ "message": "Toàn bộ nhật ký AI đã được xóa." })))
}

pub async fn import_settings(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    intelligence::import_pool_defaults().await?;
    Ok(Json(json!({ "message": "Đã nhập cấu hình pool-first từ file thành công." })))
}

pub async fn import_loom(headers: HeaderMap) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::import_loom_agents().await? {
        Ok(()) => Ok(Json(json!({ "message": "Đã nhập cấu hình Loom agents từ file JSON thành công." })).into_response()),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn sync_settings(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(json!({ "message": "Đã đồng bộ cache AI thành công." })))
}

pub async fn archetype(Json(body): Json<Value>) -> Json<Value> {
    let entropy = body.get("entropy").and_then(Value::as_f64).unwrap_or(0.5);
    let stability = body.get("stability").and_then(Value::as_f64).unwrap_or(0.5);
    let tech = body.get("tech_level").and_then(Value::as_i64).unwrap_or(1);
    let seed = body.get("seed").and_then(Value::as_i64).unwrap_or(1);
    let tick = body.get("tick").and_then(Value::as_i64).unwrap_or(0);
    let mut rng = crate::sim::orchestration::SparkRng::new(seed, tick, 0);
    let name = crate::sim::orchestration::resolve_archetype(tech, entropy, stability, rng.next_float());
    Json(json!({"archetype": name}))
}

pub async fn chat(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_token(&headers).await?;
    let messages = body.get("messages").cloned().unwrap_or_else(|| json!([]));
    match intelligence::chat(&messages).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(message) => Ok(Json(json!({"message": message})).into_response().with_status(StatusCode::SERVICE_UNAVAILABLE)),
    }
}

pub async fn diagnostics(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_token(&headers).await?;
    let driver = body.get("driver").and_then(Value::as_str).unwrap_or("zai");
    let prompt = body
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|prompt| !prompt.is_empty())
        .unwrap_or("Ping from WorldOS diagnostics. Describe your readiness in one sentence.");
    match intelligence::diagnose(driver, prompt).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(body) => Ok(Json(body).into_response().with_status(StatusCode::INTERNAL_SERVER_ERROR)),
    }
}

pub async fn loom_key_get(headers: HeaderMap) -> laravel::Result<Response> {
    issue_loom_key(&headers, &json!({})).await
}

pub async fn loom_key(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    issue_loom_key(&headers, &body).await
}

async fn issue_loom_key(headers: &HeaderMap, body: &Value) -> laravel::Result<Response> {
    let provided = headers.get("x-loom-secret").and_then(|value| value.to_str().ok()).unwrap_or("");
    if let Err(status) = intelligence::loom_secret_ok(provided) {
        let message = if status == 503 {
            "Loom service authentication is not configured."
        } else {
            "Unauthorized."
        };
        return Ok(Json(json!({ "message": message }))
            .into_response()
            .with_status(StatusCode::from_u16(status).unwrap_or(StatusCode::UNAUTHORIZED)));
    }
    match intelligence::loom_key(&body).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(_) => Ok(Json(json!({ "message": "AI Key Pool exhausted" }))
            .into_response()
            .with_status(StatusCode::SERVICE_UNAVAILABLE)),
    }
}

pub async fn simulation_settings(headers: HeaderMap) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    Ok(Json(intelligence::grouped_simulation().await?))
}

pub async fn update_simulation(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
    require_admin(&headers).await?;
    match intelligence::update_simulation(&body).await? {
        Ok(()) => Ok(Json(json!({ "message": "Simulation settings updated successfully." })).into_response()),
        Err(message) => Ok(unprocessable(message)),
    }
}

pub async fn reset_simulation(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Json<Value>> {
    require_admin(&headers).await?;
    let group = body.get("group").and_then(Value::as_str);
    intelligence::reset_simulation(group).await?;
    Ok(Json(json!({ "message": "Settings reset to system defaults." })))
}
