use laravel::prelude::*;
use serde_json::Value;

use crate::sim::read;

/// PHP `WorldController::index` trả mảng Eloquent, không bọc `{data}`.
pub async fn index() -> laravel::Result<Json<Vec<Value>>> {
    Ok(Json(read::list_worlds().await?))
}
