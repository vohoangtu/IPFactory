use laravel::axum::http::HeaderMap;
use laravel::prelude::*;
use serde_json::{json, Value};

use crate::achievement;
use crate::auth;

fn bearer(headers: &HeaderMap) -> String {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string()
}

pub async fn index(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(principal) = auth::authenticate(&bearer(&headers)).await? else {
        return Err(laravel::abort(401));
    };
    let Some(body) = achievement::list(id, principal.user_id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn claim(headers: HeaderMap, Params((id, achievement)): Params<(i64, i64)>) -> laravel::Result<Response> {
    let Some(principal) = auth::authenticate(&bearer(&headers)).await? else {
        return Err(laravel::abort(401));
    };
    match achievement::claim(id, achievement, principal.user_id).await? {
        Ok(body) => Ok(Json(body).into_response()),
        Err(403) => Ok(Json(json!({"message": "Achievement not yet unlocked in this universe"}))
            .into_response()
            .with_status(StatusCode::FORBIDDEN)),
        Err(409) => Ok(Json(json!({"message": "Already claimed"}))
            .into_response()
            .with_status(StatusCode::CONFLICT)),
        Err(404) => Err(laravel::abort(404)),
        Err(_) => Err(laravel::abort(500)),
    }
}

pub async fn evaluate(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    if auth::authenticate(&bearer(&headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    let Some(body) = achievement::evaluate(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}

pub async fn progression(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    if auth::authenticate(&bearer(&headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    let Some(body) = achievement::progression(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body))
}
