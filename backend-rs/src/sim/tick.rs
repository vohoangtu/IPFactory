//! Một lần advance: gRPC, Rule VM (nếu có DSL), ghi snapshot, publish Centrifugo.

use std::time::Instant;

use serde_json::{json, Value};

use crate::sim::grpc;
use crate::sim::post_tick::{pulse_envelope, publish_body, rules_dsl_from_env, rules_request};
use crate::sim::read;
use crate::sim::shape::advance_request;

pub struct TickOutcome {
    pub ok: bool,
    pub snapshot: Option<Value>,
    pub error_message: Option<String>,
}

pub async fn advance_universe(universe_id: i64, ticks: i64) -> laravel::Result<TickOutcome> {
    let Some(source) = read::load_for_advance(universe_id).await? else {
        return Ok(rejected("Universe not found, is halted, or is restarting"));
    };
    if matches!(source.status.as_deref(), Some("halted" | "restarting")) {
        return Ok(rejected("Universe not found, is halted, or is restarting"));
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
        Err(message) => return Ok(rejected(message)),
    };
    if !response.ok {
        return Ok(rejected(response.error_message));
    }
    let Some(snapshot) = response.snapshot else {
        return Ok(rejected("engine returned no snapshot"));
    };

    let state_vector: Value = serde_json::from_str(&snapshot.state_vector_json).unwrap_or_else(|_| json!({}));
    let mut metrics: Value = serde_json::from_str(&snapshot.metrics_json).unwrap_or_else(|_| json!({}));
    let elapsed = started.elapsed().as_secs_f64() * 1000.0 / ticks.max(1) as f64;
    if let Some(obj) = metrics.as_object_mut() {
        obj.insert("engine_health".into(), json!((100.0 - ((elapsed - 50.0) / 4.5)).clamp(0.0, 100.0)));
        obj.insert("last_tick_ms".into(), json!((elapsed * 100.0).round() / 100.0));
        obj.insert("schema_version".into(), json!(3));
    }

    if let Some(dsl) = rules_dsl_from_env() {
        match grpc::evaluate_rules(rules_request(&state_vector, &dsl, &source.world_seed)).await {
            Ok(rules) if rules.ok => {
                if let Some(obj) = metrics.as_object_mut() {
                    obj.insert("rule_vm".into(), json!(rules.outputs_json));
                }
            }
            Ok(rules) => tracing::warn!(universe_id, error = %rules.error_message, "rule vm returned an error"),
            Err(error) => tracing::warn!(universe_id, %error, "rule vm call failed"),
        }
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

    let envelope = pulse_envelope(
        universe_id,
        source.world_id,
        snapshot.tick,
        snapshot.entropy,
        snapshot.stability_index,
        source.status.as_deref().unwrap_or("active"),
        &metrics,
    );
    if let Err(error) = crate::sim::evolve::apply(universe_id, snapshot.tick as i64).await {
        tracing::warn!(universe_id, %error, "post-advance evolution skipped");
    }
    if let Err(error) = crate::sim::social::apply_configured(universe_id, snapshot.tick as i64).await {
        tracing::warn!(universe_id, %error, "social phase skipped");
    }
    if snapshot.tick % 10 == 0 {
        if let Err(error) = crate::sim::listeners::correct_stagnation(
            universe_id,
            source.world_id,
            snapshot.tick as i64,
            snapshot.entropy,
            snapshot.stability_index,
        )
        .await
        {
            tracing::warn!(universe_id, %error, "stagnation correction skipped");
        }
    }
    if let Err(error) = publish_pulse(&envelope).await {
        tracing::warn!(universe_id, %error, "centrifugo publish failed");
    }

    Ok(TickOutcome {
        ok: true,
        snapshot: Some(json!({
            "tick": snapshot.tick,
            "entropy": snapshot.entropy,
            "stability_index": snapshot.stability_index,
            "state_vector": state_vector,
            "metrics": metrics,
        })),
        error_message: None,
    })
}

fn rejected(message: impl Into<String>) -> TickOutcome {
    TickOutcome { ok: false, snapshot: None, error_message: Some(message.into()) }
}

async fn publish_pulse(envelope: &Value) -> Result<(), String> {
    let Ok(base) = std::env::var("CENTRIFUGO_URL") else {
        return Ok(());
    };
    if base.trim().is_empty() {
        return Ok(());
    }
    let key = std::env::var("CENTRIFUGO_API_KEY").unwrap_or_default();
    let url = format!("{}/api", base.trim_end_matches('/'));
    let body = publish_body(envelope);
    laravel::http::client::post(url)
        .header("X-API-Key", &key)
        .header("X-Centrifugo-Error-Mode", "any")
        .body(body, "application/json")
        .send()
        .await
        .map_err(|err| err.to_string())?;
    Ok(())
}
