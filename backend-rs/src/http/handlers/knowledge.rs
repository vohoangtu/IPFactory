use laravel::prelude::*;
use serde_json::{json, Value};

use crate::dossier;
use crate::knowledge;

pub async fn axioms() -> Json<Value> {
    Json(json!({"data": knowledge::axioms()}))
}

pub async fn axiom(Params((_universe_id, id)): Params<(i64, String)>) -> laravel::Result<Json<Value>> {
    let Some(axiom) = knowledge::find_axiom(&id) else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": {"axiom": axiom, "drift_logs": []}})))
}

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

pub async fn search(Params(universe_id): Params<i64>, Query(query): Query<SearchQuery>) -> laravel::Result<Json<Value>> {
    let body = knowledge::search(universe_id, query.q.as_deref().unwrap_or("")).await?;
    Ok(Json(json!({"data": body})))
}

pub async fn actor(Params((universe_id, actor_id)): Params<(i64, i64)>) -> laravel::Result<Json<Value>> {
    let Some(body) = knowledge::actor(universe_id, actor_id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn identity(Params(actor_id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({"data": knowledge::resolve(actor_id).await?})))
}

pub async fn show_actor(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(body) = dossier::show_actor(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({"data": body})))
}

pub async fn events(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({"data": dossier::events(id).await?})))
}

pub async fn decisions(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({"data": dossier::decisions(id).await?})))
}
