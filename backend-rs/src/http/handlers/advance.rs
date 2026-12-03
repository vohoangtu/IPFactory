use std::time::Instant;

use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::auth;
use crate::sim::grpc;
use crate::sim::read;
use crate::sim::shape::advance_request;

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

    let Some(source) = read::load_for_advance(universe_id).await? else {
        return Ok(envelope(false, None, Some("Universe not found, is halted, or is restarting")));
    };
    if matches!(source.status.as_deref(), Some("halted" | "restarting")) {
        return Ok(envelope(false, None, Some("Universe not found, is halted, or is restarting")));
    }

    let request_msg = advance_request(
        universe_id as u64,
        ticks as u64,
        source.current_tick.max(0) as u64,
        &source.state_vector,
        source.world_id.max(0) as u64,
        &source.origin,
        &source.axiom,
        &source.world_seed,
        &source.kernel_genome,
    );

    let started = Instant::now();
    let response = match grpc::advance(request_msg).await {
        Ok(response) => response,
        Err(message) => return Ok(envelope(false, None, Some(&message))),
    };
    if !response.ok {
        return Ok(envelope(false, None, Some(response.error_message.as_str())));
    }
    let Some(snapshot) = response.snapshot else {
        return Ok(envelope(false, None, Some("engine returned no snapshot")));
    };

    let state_vector: Value = serde_json::from_str(&snapshot.state_vector_json).unwrap_or_else(|_| json!({}));
    let mut metrics: Value = serde_json::from_str(&snapshot.metrics_json).unwrap_or_else(|_| json!({}));
    let elapsed = started.elapsed().as_secs_f64() * 1000.0 / ticks as f64;
    if let Some(obj) = metrics.as_object_mut() {
        obj.insert(
            "engine_health".into(),
            json!((100.0 - ((elapsed - 50.0) / 4.5)).clamp(0.0, 100.0)),
        );
        obj.insert("last_tick_ms".into(), json!((elapsed * 100.0).round() / 100.0));
        obj.insert("schema_version".into(), json!(3));
    }

    read::persist_advance(
        universe_id,
        snapshot.tick as i64,
        &state_vector,
        snapshot.entropy,
        snapshot.stability_index,
        &metrics,
        snapshot.sci,
    )
    .await?;

    Ok(envelope(
        true,
        Some(json!({
            "tick": snapshot.tick,
            "entropy": snapshot.entropy,
            "stability_index": snapshot.stability_index,
            "state_vector": state_vector,
            "metrics": metrics,
        })),
        None,
    ))
}

fn envelope(ok: bool, snapshot: Option<Value>, error: Option<&str>) -> Json<Value> {
    Json(json!({
        "data": {
            "ok": ok,
            "snapshot": snapshot,
            "error_message": error,
        }
    }))
}
