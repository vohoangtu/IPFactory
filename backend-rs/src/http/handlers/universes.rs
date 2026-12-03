use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::auth;
use crate::sim::read;

#[laravel::input]
#[validate(anyone)]
pub struct CreateUniverseBody {
    #[validate(required, max_length(255))]
    name: String,
    base_genre: Option<String>,
}

#[laravel::query]
pub struct UniverseIndex {
    world_id: Option<i64>,
}

pub async fn index(Query(query): Query<UniverseIndex>) -> laravel::Result<Json<Value>> {
    let rows = read::list_universes(query.world_id).await?;
    Ok(Json(json!({ "data": rows })))
}

#[laravel::query]
pub struct SnapshotQuery {
    limit: Option<i64>,
}

pub async fn snapshots(Params(id): Params<i64>, Query(query): Query<SnapshotQuery>) -> laravel::Result<Json<Value>> {
    let limit = query.limit.unwrap_or(50).clamp(1, 500);
    let rows = read::list_snapshots(id, limit).await?;
    Ok(Json(json!({ "data": rows })))
}

pub async fn metrics(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = read::metrics(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({ "data": body })))
}

pub async fn actors(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": read::list_actors(id).await? })))
}

pub async fn chronicles(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": read::list_chronicles(id).await? })))
}

pub async fn store(input: ValidRequest<CreateUniverseBody>) -> laravel::Result<Response> {
    let header = input.request().header("authorization").unwrap_or("").to_string();
    if auth::authorize(&header, "world:write").await?.is_none() {
        return Err(laravel::abort(401));
    }
    let id = read::create_genesis(input.name.trim(), input.base_genre.as_deref(), &json!({})).await?;
    let Some(detail) = read::find_universe(id).await? else {
        return Err(laravel::abort(500));
    };
    Ok(Json(json!({ "ok": true, "data": detail })).into_response().with_status(StatusCode::CREATED))
}

pub async fn toggle(headers: laravel::axum::http::HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let header = headers.get("authorization").and_then(|value| value.to_str().ok()).unwrap_or("");
    if auth::authorize(header, "world:write").await?.is_none() {
        return Err(laravel::abort(401));
    }
    let Some(status) = read::toggle_status(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({
        "ok": true,
        "new_status": status,
        "data": { "id": id, "status": status }
    })))
}

pub async fn destroy(headers: laravel::axum::http::HeaderMap, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let header = headers.get("authorization").and_then(|value| value.to_str().ok()).unwrap_or("");
    if auth::authorize(header, "world:write").await?.is_none() {
        return Err(laravel::abort(401));
    }
    if !read::delete_universe(id).await? {
        return Err(laravel::abort(404));
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(row) = read::find_universe(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({ "data": row })))
}
