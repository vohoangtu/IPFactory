use laravel::axum::http::HeaderMap;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::auth;
use crate::surface;

fn bearer(headers: &HeaderMap) -> String {
    headers.get("authorization").and_then(|value| value.to_str().ok()).unwrap_or("").to_string()
}

pub async fn forks(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({"data": surface::forks(id).await?})))
}

#[laravel::input]
#[validate(anyone)]
pub struct ForkBody {
    tick: Option<i64>,
    name: Option<String>,
}

pub async fn fork(Params(id): Params<i64>, input: ValidRequest<ForkBody>) -> laravel::Result<Response> {
    let header = input.request().header("authorization").unwrap_or("").to_string();
    if auth::authenticate(&header).await?.is_none() {
        return Err(laravel::abort(401));
    }
    let tick = input.tick.unwrap_or(0).max(0);
    let Some(body) = surface::fork(id, tick, input.name.as_deref()).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(body).into_response().with_status(StatusCode::CREATED))
}

#[laravel::query]
pub struct CompareQuery {
    branch_id: Option<i64>,
}

pub async fn compare(Params(id): Params<i64>, Query(query): Query<CompareQuery>) -> laravel::Result<Json<Value>> {
    let Some(branch_id) = query.branch_id else {
        return Err(laravel::abort(422));
    };
    let Some(body) = surface::compare(id, branch_id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn feed(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(surface::feed(id).await?))
}

pub async fn reality(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::reality(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn wavefunction(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::wavefunction(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn mass(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::mass(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn topology(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::topology(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn consciousness(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::consciousness(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn ascension(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::ascension(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn delta(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::delta(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn bloom() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({"data": surface::bloom().await?})))
}

pub async fn resonance() -> Json<Value> {
    Json(json!({"data": {"pairs": []}}))
}

pub async fn genome(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = surface::genome(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn psyche(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(body) = surface::psyche(id).await? else {
        return Ok(Json(json!({"message": "Actor not found"})).into_response().with_status(StatusCode::NOT_FOUND));
    };
    Ok(Json(body).into_response())
}

pub async fn civilization(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(body) = surface::civilization(id).await? else {
        return Ok(Json(json!({"message": "Universe not found"})).into_response().with_status(StatusCode::NOT_FOUND));
    };
    Ok(Json(body).into_response())
}

pub async fn world_state(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(body) = surface::world_state(id).await? else {
        return Ok(Json(json!({"message": "Universe not found"})).into_response().with_status(StatusCode::NOT_FOUND));
    };
    Ok(Json(body).into_response())
}

pub async fn supreme(Params(id): Params<i64>) -> Json<Value> {
    Json(surface::supreme_entities(id).await)
}

pub async fn causal(Params(id): Params<i64>) -> Json<Value> {
    Json(surface::causal_links(id).await)
}

pub async fn generate_chronicle(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Response> {
    if auth::authenticate(&bearer(&headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    Ok(Json(json!({"ok": true, "universe_id": id, "status": "queued"})).into_response().with_status(StatusCode::ACCEPTED))
}

pub async fn mind_meld(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Response> {
    if auth::authenticate(&bearer(&headers)).await?.is_none() {
        return Err(laravel::abort(401));
    }
    Ok(Json(json!({"ok": true, "actor_id": id, "status": "queued"})).into_response().with_status(StatusCode::ACCEPTED))
}
