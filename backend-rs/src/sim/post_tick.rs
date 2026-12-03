//! Việc làm sau một tick: envelope Centrifugo và yêu cầu Rule VM.
//! Rule VM chỉ chạy khi `WORLDOS_RULES_DSL` khác rỗng. Publish chỉ chạy khi
//! `CENTRIFUGO_URL` được đặt. Cả hai lỗi không hoàn tác snapshot đã ghi.

use serde_json::{json, Value};

use crate::realtime::publish_frame;
use crate::sim::grpc::proto;

pub fn pulse_envelope(universe_id: i64, world_id: i64, tick: u64, entropy: f64, stability: f64, status: &str, metrics: &Value) -> Value {
    json!({
        "id": format!("pulse-{universe_id}-{tick}"),
        "type": "universe.pulsed",
        "tick": tick,
        "universe_id": universe_id,
        "world_id": world_id,
        "severity": "info",
        "occurred_at": "1970-01-01T00:00:00Z",
        "payload": {
            "entropy": entropy,
            "stability_index": stability,
            "status": status,
            "metrics": metrics,
        }
    })
}

pub fn publish_body(envelope: &Value) -> String {
    let channel = format!("universes:{}", envelope["universe_id"]);
    publish_frame(&channel, envelope)
}

pub fn rules_request(state: &Value, dsl: &str, world_seed: &Value) -> proto::EvaluateRulesRequest {
    proto::EvaluateRulesRequest {
        state_json: serde_json::to_string(state).unwrap_or_else(|_| "{}".into()),
        rules_dsl: dsl.to_string(),
        world_seed: world_seed_u64(world_seed),
    }
}

fn world_seed_u64(value: &Value) -> u64 {
    match value {
        Value::Number(number) => number.as_u64().unwrap_or(0),
        Value::Object(map) => map.get("seed").and_then(Value::as_u64).unwrap_or(0),
        _ => 0,
    }
}

pub fn rules_dsl_from_env() -> Option<String> {
    std::env::var("WORLDOS_RULES_DSL").ok().filter(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_matches_the_frontend_contract() {
        let metrics = json!({"schema_version": 3});
        let envelope = pulse_envelope(5, 3, 8, 0.2, 0.4, "active", &metrics);
        assert_eq!(envelope["type"], "universe.pulsed");
        assert_eq!(envelope["tick"], 8);
        assert_eq!(envelope["universe_id"], 5);
        assert_eq!(envelope["world_id"], 3);
        assert!(envelope["id"].as_str().unwrap().starts_with("pulse-"));
        let body = publish_body(&envelope);
        assert!(body.contains("\"channel\":\"universes:5\""));
        assert!(body.ends_with('\n'));
    }

    #[test]
    fn rules_request_reads_object_seed() {
        let request = rules_request(&json!({"tick": 1}), "rule entropy > 1 => emit_event x", &json!({"seed": 42}));
        assert_eq!(request.world_seed, 42);
        assert!(request.state_json.contains("tick"));
    }
}
