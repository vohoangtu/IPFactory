use laravel::axum::http::{HeaderMap, Method};
use laravel::prelude::*;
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
