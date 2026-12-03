use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::auth;
use crate::sim::tick::advance_universe;

#[laravel::input]
#[validate(anyone)]
pub struct AdvanceBody {
    #[validate(required)]
    universe_id: i64,
    ticks: Option<i64>,
}

pub async fn advance(input: ValidRequest<AdvanceBody>) -> laravel::Result<Json<Value>> {
    let header = input.request().header("authorization").unwrap_or("");
    if auth::authorize(header, "simulation:advance").await?.is_none() {
        return Err(laravel::abort(401));
    }

    let universe_id = input.universe_id;
    if universe_id < 1 {
        return Err(laravel::abort(422));
    }
    let ticks = input.ticks.unwrap_or(1).clamp(1, 1000);
    let outcome = advance_universe(universe_id, ticks).await?;
    Ok(Json(json!({
        "data": {
            "ok": outcome.ok,
            "snapshot": outcome.snapshot,
            "error_message": outcome.error_message,
        }
    })))
}
