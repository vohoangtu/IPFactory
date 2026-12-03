use laravel::axum::http::{HeaderMap, Method};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::{json, Value};

use crate::auth;
use crate::intelligence;
use crate::narrative;

fn bearer(headers: &HeaderMap) -> String {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string()
}

pub async fn webhook(headers: HeaderMap, Json(body): Json<Value>) -> laravel::Result<Response> {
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
    match narrative::receive(&body).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(404) => Ok(Json(json!({"ok": false, "error": "universe_not_found"}))
            .into_response()
            .with_status(StatusCode::NOT_FOUND)),
        Err(status) => Ok(StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR).into_response()),
    }
}

#[laravel::query]
pub struct ChronicleQuery {
    universe_id: Option<i64>,
    world_id: Option<i64>,
    page: Option<i64>,
    per_page: Option<i64>,
}

pub async fn loom_chronicles(Query(query): Query<ChronicleQuery>) -> laravel::Result<Json<Value>> {
    Ok(Json(
        narrative::chronicles(
            query.universe_id.unwrap_or(0),
            query.world_id.unwrap_or(0),
            query.page.unwrap_or(1),
            query.per_page.unwrap_or(100),
        )
        .await?,
    ))
}

pub async fn loom_character(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(body) = narrative::character(id).await? else {
        return Ok(Json(json!({"error": "Character not found"})).into_response().with_status(StatusCode::NOT_FOUND));
    };
    Ok(Json(body).into_response())
}

pub async fn loom_world(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(body) = narrative::world_snapshot(id).await? else {
        return Ok(Json(json!({"error": "World not found"})).into_response().with_status(StatusCode::NOT_FOUND));
    };
    Ok(Json(body).into_response())
}

pub async fn omen(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = narrative::omen(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn task_status(Params(task_id): Params<String>) -> Response {
    let base = std::env::var("LOOM_URL").unwrap_or_else(|_| "http://narrative_loom:8001".into());
    let url = format!("{}/tasks/{task_id}/status", base.trim_end_matches('/'));
    let sent = laravel::http::client::get(url).timeout(5.seconds()).send().await;
    let Ok(response) = sent else {
        return Json(json!({
            "status": "error",
            "task_id": task_id,
            "message": "Failed to reach NarrativeLoom task status endpoint.",
        }))
        .into_response()
        .with_status(StatusCode::SERVICE_UNAVAILABLE);
    };
    if !response.successful() {
        return Json(json!({
            "status": "error",
            "task_id": task_id,
            "message": "NarrativeLoom task status is unavailable.",
        }))
        .into_response()
        .with_status(response.status());
    }
    let data: Value = response.json().unwrap_or(Value::Null);
    Json(data).into_response()
}

pub async fn loom_get(headers: HeaderMap, method: Method, Params(path): Params<String>) -> laravel::Result<Response> {
    forward(&headers, &method, &path, None).await
}

pub async fn loom_post(headers: HeaderMap, method: Method, Params(path): Params<String>, Json(body): Json<Value>) -> laravel::Result<Response> {
    forward(&headers, &method, &path, Some(&body)).await
}

async fn forward(headers: &HeaderMap, method: &Method, path: &str, body: Option<&Value>) -> laravel::Result<Response> {
    if auth::authenticate(&bearer(headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    match narrative::forward(method, path, body).await? {
        Ok((status, data)) => Ok(Json(data).into_response().with_status(StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY))),
        Err(message) if message == "Invalid loom path" => Ok(Json(json!({"ok": false, "error": message}))
            .into_response()
            .with_status(StatusCode::BAD_REQUEST)),
        Err(message) => Ok(Json(json!({"ok": false, "error": message}))
            .into_response()
            .with_status(StatusCode::SERVICE_UNAVAILABLE)),
    }
}
