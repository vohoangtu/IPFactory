//! Công thức dashboard PHP (`WavefunctionProjector`, `InformationalMassProjector`,
//! `TopologyProjector`, `ConsciousnessFieldProjector`, `AscensionStatusProjector`).
//! Đầu vào là `state_vector` đã lưu, không đọc file mutation của PHP.

use serde_json::{json, Map, Value};

pub fn wavefunction(universe_id: i64, state: &Value, entropy: f64, stability: f64, tick: i64, mutation_history_size: i64) -> Value {
    let fields = object(state.get("fields"));
    let pressures = object(state.get("pressures"));
    let density = num(state.pointer("/meta/information_density"), 0.0);
    let attractor = state.get("active_attractor").and_then(Value::as_str).unwrap_or("none");
    let collapse = (entropy * (1.0 - stability) * (1.0 + density)).clamp(0.0, 1.0);
    json!({
        "universe_id": universe_id,
        "tick": tick,
        "wavefunction": {
            "entropy": entropy,
            "stability_index": stability,
            "information_density": density,
            "active_attractor": attractor,
            "collapse_probability": (collapse * 10_000.0).round() / 10_000.0,
            "fields": fields,
            "pressures": pressures,
        },
        "causal_topology": {
            "ancestor_ids": state.pointer("/meta/ancestor_universe_ids").cloned().unwrap_or_else(|| json!([])),
            "residual_seeds": state.pointer("/meta/residual_seeds").cloned().unwrap_or_else(|| json!([])),
            "inherited_attractor": state.pointer("/meta/inherited_attractor").and_then(Value::as_str).unwrap_or("none"),
        },
        "autopoiesis": {
            "enabled": true,
            "entropy_threshold": 0.70,
            "mutation_history_size": mutation_history_size,
            "last_mutation_vector": state.pointer("/meta/last_autopoiesis_vector").cloned().unwrap_or(Value::Null),
        },
    })
}

pub fn informational_mass(universe_id: i64, state: &Value, entropy: f64, tick: i64) -> Value {
    let fields = object(state.get("fields"));
    let density = num(state.pointer("/meta/information_density"), 0.0);
    let mut contributions = Vec::new();
    let mut field_mass = 0.0;
    if let Some(map) = fields.as_object() {
        for (key, value) in map {
            let mass = (num(Some(value), 0.0) * (1.0 - entropy)).max(0.0);
            field_mass += mass;
            contributions.push(json!({"field": key, "mass": (mass * 10_000.0).round() / 10_000.0}));
        }
    }
    let total = field_mass * (1.0 + density);
    let risk = if density > 0.95 { "CRITICAL" } else if density > 0.8 { "HIGH" } else { "NORMAL" };
    json!({
        "universe_id": universe_id,
        "tick": tick,
        "informational_mass": (total * 10_000.0).round() / 10_000.0,
        "information_density": density,
        "field_contributions": contributions,
        "singularity_risk": risk,
    })
}

pub fn topology(universe_id: i64, state: &Value, tick: i64) -> Value {
    let zones = state.get("zones").and_then(Value::as_array).cloned().unwrap_or_default();
    let neighbors = state.get("neighboring_realities").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (index, zone) in zones.iter().enumerate() {
        nodes.push(json!({
            "id": format!("zone_{index}"),
            "type": "zone",
            "label": zone.get("name").and_then(Value::as_str).unwrap_or("zone"),
            "metrics": {
                "population": num(zone.pointer("/state/population_proxy"), 0.5),
                "stability": num(zone.pointer("/state/stability"), 1.0),
            },
        }));
    }
    for neighbor in neighbors {
        let nid = neighbor.get("id").and_then(Value::as_i64).unwrap_or(0);
        nodes.push(json!({
            "id": format!("uni_{nid}"),
            "type": "universe",
            "label": neighbor.get("name").and_then(Value::as_str).unwrap_or(""),
            "metrics": {
                "entropy": num(neighbor.get("entropy"), 0.5),
                "similarity": num(neighbor.get("similarity"), 1.0),
            },
        }));
        edges.push(json!({
            "id": format!("e_trade_{universe_id}_{nid}"),
            "source": format!("uni_{universe_id}"),
            "target": format!("uni_{nid}"),
            "type": "quantum_trade",
            "label": "Quantum Trade Route",
            "intensity": num(neighbor.get("similarity"), 0.8),
        }));
    }
    json!({"universe_id": universe_id, "tick": tick, "topology": {"nodes": nodes, "edges": edges}})
}

pub fn consciousness(universe_id: i64, state: &Value) -> Value {
    let zones = state.get("zones").and_then(Value::as_array).cloned().unwrap_or_default();
    let resonance = num(state.get("resonance_field"), 0.0);
    let fields = object(state.get("fields"));
    let mut heatmap = Vec::new();
    for (index, zone) in zones.iter().enumerate() {
        let bias = num(zone.pointer("/state/religious_pressure"), 0.0) * 0.4
            + num(zone.pointer("/state/innovation_pressure"), 0.0) * 0.3;
        let intensity = (resonance * 0.6 + bias).min(1.0);
        let phase = if resonance > 0.8 { "APOTHEOSIS" } else if resonance > 0.4 { "AWAKENING" } else { "DORMANT" };
        heatmap.push(json!({
            "zone_id": index,
            "x": zone.get("x").and_then(Value::as_i64).unwrap_or((index % 5) as i64),
            "y": zone.get("y").and_then(Value::as_i64).unwrap_or((index / 5) as i64),
            "intensity": (intensity * 10_000.0).round() / 10_000.0,
            "phase": phase,
        }));
    }
    let primary = fields.as_object().and_then(|map| {
        map.iter().max_by(|left, right| num(Some(left.1), 0.0).partial_cmp(&num(Some(right.1), 0.0)).unwrap_or(std::cmp::Ordering::Equal)).map(|(key, _)| key.clone())
    }).unwrap_or_else(|| "none".into());
    json!({"universe_id": universe_id, "global_resonance": resonance, "primary_dimension": primary, "heatmap": heatmap})
}

pub fn ascension(universe_id: i64, state: &Value, entropy: f64) -> Value {
    let knowledge = num(state.pointer("/fields/knowledge"), 0.0);
    let meaning = num(state.pointer("/fields/meaning"), 0.5);
    let collapse = num(state.pointer("/pressures/collapse_pressure"), 0.0);
    let asc = num(state.pointer("/pressures/ascension_pressure"), 0.0);
    let stability = num(state.pointer("/pressures/stability"), 0.5);
    json!({
        "universe_id": universe_id,
        "singularity_probability": ((knowledge * (1.0 - stability)) * 10_000.0).round() / 10_000.0,
        "filters": [
            {"id": "bio_entropy", "name": "Entropy Sinh Học", "status": if entropy < 0.3 { "PASSED" } else { "ACTIVE" }, "progress": (1.0 - entropy).min(1.0)},
            {"id": "tech_singularity", "name": "Kỳ Dị Công Nghệ", "status": if knowledge > 0.9 { "DANGER" } else { "ACTIVE" }, "progress": knowledge},
            {"id": "meaning_void", "name": "Hư Vô Ý Nghĩa", "status": if meaning < 0.2 { "FAILED" } else { "ACTIVE" }, "progress": meaning},
            {"id": "causal_debt", "name": "Nợ Nhân Quả", "status": if collapse > 0.7 { "WARNING" } else { "ACTIVE" }, "progress": 1.0 - collapse},
            {"id": "ascension_threshold", "name": "Ngưỡng Cửa Thăng Hoa", "status": if asc > 0.8 { "OPEN" } else { "LOCKED" }, "progress": asc},
        ],
    })
}

pub fn inertia_shock(entropy_rate: f64, volatility: f64) -> (f64, f64, &'static str) {
    (
        entropy_rate * 1.5,
        volatility + 0.2,
        "Thiên Đạo rúng động: Một làn sóng hỗn mang được tiêm vào thực tại để phá vỡ sự trì trệ.",
    )
}

pub fn is_stagnant(delta_entropy: f64, delta_stability: f64) -> bool {
    delta_entropy < 0.005 && delta_stability < 0.005
}

fn object(value: Option<&Value>) -> Value {
    value.filter(|item| item.is_object()).cloned().unwrap_or_else(|| Value::Object(Map::new()))
}

fn num(value: Option<&Value>, default: f64) -> f64 {
    value.and_then(Value::as_f64).or_else(|| value.and_then(Value::as_i64).map(|item| item as f64)).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn wavefunction_matches_the_php_collapse_formula() {
        let state = json!({"meta": {"information_density": 0.2}, "fields": {"knowledge": 0.4}, "active_attractor": "order"});
        let body = wavefunction(7, &state, 0.5, 0.5, 12, 2);
        assert_eq!(body["wavefunction"]["collapse_probability"], 0.3);
        assert_eq!(body["wavefunction"]["active_attractor"], "order");
        assert_eq!(body["autopoiesis"]["entropy_threshold"], 0.7);
    }

    #[test]
    fn mass_uses_field_weight_times_one_minus_entropy() {
        let state = json!({"meta": {"information_density": 0.5}, "fields": {"knowledge": 0.4, "meaning": 0.2}});
        let body = informational_mass(3, &state, 0.5, 4);
        assert_eq!(body["field_contributions"][0]["mass"], 0.2);
        assert_eq!(body["informational_mass"], 0.45);
        assert_eq!(body["singularity_risk"], "NORMAL");
    }

    #[test]
    fn stagnation_shock_matches_correction_action() {
        let (rate, volatility, message) = inertia_shock(1.0, 0.1);
        assert!((rate - 1.5).abs() < 1e-9);
        assert!((volatility - 0.3).abs() < 1e-9);
        assert!(message.contains("trì trệ"));
        assert!(is_stagnant(0.001, 0.004));
        assert!(!is_stagnant(0.01, 0.0));
    }
}
