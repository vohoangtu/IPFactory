use laravel::prelude::*;
use serde_json::{json, Value};

use crate::sim::read;

#[laravel::query]
pub struct UniverseIndex {
    world_id: Option<i64>,
}

pub async fn index(Query(query): Query<UniverseIndex>) -> laravel::Result<Json<Value>> {
    let rows = read::list_universes(query.world_id).await?;
    Ok(Json(json!({ "data": rows })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(row) = read::find_universe(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({ "data": row })))
}
