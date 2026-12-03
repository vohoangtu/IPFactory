//! Hình JSON khớp resource PHP (`UniverseSummaryResource`, `WorldResource`,
//! `SnapshotResource`) và payload gRPC mà `GrpcRequestBuilder` gửi cho engine.

use serde_json::{json, Map, Value};

use crate::sim::grpc::proto;

/// Genome mặc định đã hiệu chuẩn, cùng số với `KernelMutationService::DEFAULT_GENOME`.
const DEFAULT_GENOME: [(&str, f64); 10] = [
    ("diffusion_rate", 0.007502435500062972),
    ("entropy_coefficient", 1.8127075739240304),
    ("mutation_rate", 0.02934905167352998),
    ("attractor_gravity", 1.5659595174906036),
    ("complexity_bonus", 1.2935979652903693),
    ("entropy_sink_rate", 0.030719800418673737),
    ("entropy_order_coupling", 2.3390024979827944),
    ("param_spread", 0.8649165706270756),
    ("myth_decay_per_tick", 0.9954972432926025),
    ("scar_decay_per_tick", 0.99283193035378),
];

pub fn dominant_trait(traits: &Value) -> Option<String> {
    let object = traits.as_object()?;
    let mut best: Option<(String, f64)> = None;
    for (key, value) in object {
        let Some(score) = value.as_f64() else { continue };
        if best.as_ref().is_none_or(|(_, current)| score > *current) {
            best = Some((key.clone(), score));
        }
    }
    best.map(|(key, _)| {
        let spaced = key.replace('_', " ");
        let mut chars = spaced.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    })
}

pub fn chronicle_type(raw: Option<&str>) -> &'static str {
    match raw {
        Some("war" | "battle" | "collapse" | "conflict") => "conflict",
        Some("revelation" | "research" | "innovation" | "discovery") => "discovery",
        Some("regime" | "council" | "dynasty" | "institution") => "institution",
        _ => "transition",
    }
}

pub fn normalize_status(status: Option<&str>) -> &'static str {
    match status {
        Some("active") => "active",
        Some("forked") => "forked",
        _ => "paused",
    }
}

pub fn parse_json(text: Option<&str>) -> Value {
    text.and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or(Value::Null)
}

fn object(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

pub fn state_input_json(universe_id: u64, tick: u64, state_vector: &Value) -> Vec<u8> {
    let mut obj = object(state_vector).cloned().unwrap_or_default();
    obj.insert("universe_id".into(), json!(universe_id));
    obj.insert("tick".into(), json!(tick));
    if !obj.contains_key("global_entropy") {
        let entropy = obj.get("entropy").cloned().unwrap_or(json!(0.0));
        obj.insert("global_entropy".into(), entropy);
    }
    if !obj.contains_key("knowledge_core") {
        obj.insert("knowledge_core".to_string(), json!(0.0));
    }
    for key in ["zones", "scars", "attractors", "dark_attractors", "macro_agents"] {
        if !obj.contains_key(key) {
            obj.insert(key.to_string(), json!([]));
        }
    }
    serde_json::to_vec(&Value::Object(obj)).unwrap_or_else(|_| b"{}".to_vec())
}

fn genome_from(value: &Value) -> proto::KernelGenome {
    let map = object(value);
    let num = |key: &str, default: f64| -> f64 {
        map.and_then(|m| m.get(key))
            .and_then(Value::as_f64)
            .unwrap_or(default)
    };
    let mut defaults = Map::new();
    for (key, value) in DEFAULT_GENOME {
        defaults.insert((*key).to_string(), json!(value));
    }
    proto::KernelGenome {
        diffusion_rate: num("diffusion_rate", defaults["diffusion_rate"].as_f64().unwrap()),
        entropy_coefficient: num("entropy_coefficient", defaults["entropy_coefficient"].as_f64().unwrap()),
        mutation_rate: num("mutation_rate", defaults["mutation_rate"].as_f64().unwrap()),
        attractor_gravity: num("attractor_gravity", defaults["attractor_gravity"].as_f64().unwrap()),
        complexity_bonus: num("complexity_bonus", defaults["complexity_bonus"].as_f64().unwrap()),
        entropy_sink_rate: num("entropy_sink_rate", defaults["entropy_sink_rate"].as_f64().unwrap()),
        entropy_order_coupling: num(
            "entropy_order_coupling",
            defaults["entropy_order_coupling"].as_f64().unwrap(),
        ),
        param_spread: num("param_spread", defaults["param_spread"].as_f64().unwrap()),
        myth_decay_per_tick: num("myth_decay_per_tick", defaults["myth_decay_per_tick"].as_f64().unwrap()),
        scar_decay_per_tick: num("scar_decay_per_tick", defaults["scar_decay_per_tick"].as_f64().unwrap()),
    }
}

pub fn advance_request(
    universe_id: u64,
    ticks: u64,
    current_tick: u64,
    state_vector: &Value,
    world_id: u64,
    origin: &str,
    axiom: &Value,
    world_seed: &Value,
    kernel_genome: &Value,
) -> proto::AdvanceRequest {
    let tick = state_vector
        .get("tick")
        .and_then(Value::as_u64)
        .unwrap_or(current_tick);
    let genome = object(kernel_genome).map(|_| genome_from(kernel_genome));
    proto::AdvanceRequest {
        universe_id,
        ticks,
        state_input: state_input_json(universe_id, tick, state_vector),
        world_config: Some(proto::WorldConfig {
            world_id,
            origin: origin.to_string(),
            axiom_json: serde_json::to_string(axiom).unwrap_or_else(|_| "null".into()),
            world_seed_json: serde_json::to_string(world_seed).unwrap_or_else(|_| "null".into()),
            genome,
        }),
    }
}

pub struct WorldFields<'a> {
    pub id: i64,
    pub name: &'a str,
    pub slug: &'a str,
    pub origin: &'a str,
    pub axiom: &'a Value,
    pub current_genre: Option<&'a str>,
    pub base_genre: Option<&'a str>,
    pub is_autonomic: bool,
}

pub fn world_json(world: &WorldFields<'_>) -> Value {
    json!({
        "id": world.id,
        "name": world.name,
        "slug": world.slug,
        "origin": world.origin,
        "axiom": world.axiom,
        "current_genre": world.current_genre,
        "base_genre": world.base_genre,
        "is_autonomic": world.is_autonomic,
    })
}

pub struct SnapshotFields<'a> {
    pub id: i64,
    pub universe_id: i64,
    pub tick: i64,
    pub schema_version: i32,
    pub created_at: Option<&'a str>,
    pub entropy: f64,
    pub stability_index: f64,
    pub metrics: &'a Value,
}

pub fn snapshot_json(snapshot: &SnapshotFields<'_>) -> Value {
    let summary = format!("Snapshot {}", snapshot.tick);
    json!({
        "id": snapshot.id,
        "universe_id": snapshot.universe_id,
        "tick": snapshot.tick,
        "schema_version": snapshot.schema_version,
        "label": summary,
        "created_at": snapshot.created_at,
        "summary": summary,
        "note": summary,
        "entropy": snapshot.entropy,
        "stability_index": snapshot.stability_index,
        "metrics": snapshot.metrics,
    })
}

pub struct UniverseFields<'a> {
    pub id: i64,
    pub world_id: i64,
    pub name: Option<&'a str>,
    pub status: Option<&'a str>,
    pub current_tick: i64,
    pub epoch: i64,
    pub structural_coherence: f64,
    pub entropy: f64,
    pub informational_mass: f64,
    pub branch_count: i64,
    pub anomaly_count: i64,
    pub world_name: Option<&'a str>,
    pub world: Option<Value>,
    pub latest_snapshot: Option<Value>,
}

pub fn universe_summary(row: &UniverseFields<'_>) -> Value {
    let name = match row.name.map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) => name.to_string(),
        None => match row.world_name {
            Some(world) => format!("{world} Universe {}", row.id),
            None => format!("Universe {}", row.id),
        },
    };
    let focus = match row.world_name {
        Some(world) => format!("Observed branch of {world}."),
        None => "Observed universe branch.".to_string(),
    };
    let stability = if row.structural_coherence > 0.0 {
        (row.structural_coherence * 100.0 * 100.0).round() / 100.0
    } else {
        let index = row
            .latest_snapshot
            .as_ref()
            .and_then(|snap| snap.get("stability_index"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        (index * 100.0 * 100.0).round() / 100.0
    };
    let era: Value = if row.epoch == 0 {
        json!("Genesis")
    } else {
        json!(row.epoch)
    };

    json!({
        "id": row.id,
        "world_id": row.world_id,
        "name": name,
        "status": normalize_status(row.status),
        "current_tick": row.current_tick,
        "era": era,
        "focus": focus,
        "stability": stability,
        "structural_coherence": row.structural_coherence,
        "entropy": row.entropy,
        "informational_mass": row.informational_mass,
        "branch_count": row.branch_count,
        "anomaly_count": row.anomaly_count,
        "world": row.world,
        "latest_snapshot": row.latest_snapshot,
    })
}

pub fn universe_detail(summary: Value, state_vector: &Value, axioms: &Value) -> Value {
    let mut detail = summary;
    if let Some(obj) = detail.as_object_mut() {
        obj.insert("state_vector".into(), state_vector.clone());
        obj.insert("axioms".into(), axioms.clone());
    }
    detail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_and_chronicle_labels_match_php() {
        assert_eq!(dominant_trait(&json!({"war_drive": 0.2, "mercy": 0.9})).as_deref(), Some("Mercy"));
        assert_eq!(chronicle_type(Some("battle")), "conflict");
        assert_eq!(chronicle_type(Some("note")), "transition");
    }

    #[test]
    fn summary_matches_php_resource_fallbacks() {
        let summary = universe_summary(&UniverseFields {
            id: 7,
            world_id: 3,
            name: None,
            status: Some("inactive"),
            current_tick: 12,
            epoch: 0,
            structural_coherence: 0.0,
            entropy: 0.2,
            informational_mass: 1.5,
            branch_count: 2,
            anomaly_count: 0,
            world_name: Some("Aethel"),
            world: Some(json!({"id": 3, "name": "Aethel"})),
            latest_snapshot: Some(json!({"stability_index": 0.5})),
        });
        assert_eq!(summary["name"], "Aethel Universe 7");
        assert_eq!(summary["status"], "paused");
        assert_eq!(summary["era"], "Genesis");
        assert_eq!(summary["stability"], 50.0);
        assert_eq!(summary["focus"], "Observed branch of Aethel.");
    }

    #[test]
    fn state_input_fills_required_universe_state_keys() {
        let bytes = state_input_json(4, 9, &json!({"entropy": 0.3}));
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["universe_id"], 4);
        assert_eq!(value["tick"], 9);
        assert_eq!(value["global_entropy"], 0.3);
        assert_eq!(value["zones"], json!([]));
    }

    #[test]
    fn advance_request_carries_world_seed_json() {
        let request = advance_request(
            4,
            2,
            8,
            &json!({"tick": 8, "zones": []}),
            3,
            "generic",
            &json!({"g": 1}),
            &json!({"seed": 99}),
            &Value::Null,
        );
        assert_eq!(request.universe_id, 4);
        assert_eq!(request.ticks, 2);
        assert!(request.world_config.as_ref().unwrap().genome.is_none());
        assert!(request.world_config.as_ref().unwrap().world_seed_json.contains("99"));
        let state: Value = serde_json::from_slice(&request.state_input).unwrap();
        assert_eq!(state["tick"], 8);
    }
}
