use laravel::prelude::*;
use serde_json::{json, Value};

use crate::sim::read;

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let Some(row) = read::find_chronicle(id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({ "data": row })))
}
