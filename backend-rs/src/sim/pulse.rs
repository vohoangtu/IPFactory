//! Nhịp `worldos:pulse` cho world `is_autonomic`.
//!
//! Trước Advance: WorldRegulator sửa axiom, MultiverseScheduler xếp ưu tiên.
//! Sau Advance: EvolutionarySpark ghi fact khi vũ trụ trì trệ.
//! Toán tick vẫn là kernel. Xem `orchestration`.
//!
//! Bảng `jobs` của Laravel PHP chứa payload serialize của PHP. Worker Rust không đọc
//! được payload đó. PHP worker phải chạy đến khi `jobs` trống. Mỗi nhịp chỉ đếm và ghi log.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use crate::sim::orchestration::{self, priority};
use crate::sim::tick::advance_universe;

#[derive(FromRow)]
struct CountRow {
    n: i64,
}

pub async fn legacy_database_jobs() -> laravel::Result<i64> {
    let row = db::query!("SELECT COUNT(*)::bigint AS n FROM jobs")
        .select_one_as::<CountRow>()
        .await?;
    Ok(row.map(|row| row.n).unwrap_or(0))
}

pub async fn pulse_autonomic(ticks: i64) -> laravel::Result<Vec<(i64, String)>> {
    match legacy_database_jobs().await {
        Ok(count) if count > 0 => tracing::warn!(
            count,
            "PHP database queue still has jobs; the PHP worker must drain them. Rust does not execute serialized PHP payloads."
        ),
        Ok(_) => {}
        Err(error) => tracing::info!(%error, "legacy jobs table was not counted"),
    }

    let worlds = db::query!(
        "SELECT id, axiom::text AS axiom FROM worlds WHERE is_autonomic IS TRUE ORDER BY id"
    )
    .select_as::<WorldRow>()
    .await?;
    let budget = std::env::var("WORLDOS_TICK_BUDGET").ok().and_then(|value| value.parse::<usize>().ok()).unwrap_or(0);
    let mut results = Vec::new();
    for world in worlds {
        let universes = db::query!(
            "SELECT id, status, current_tick, entropy, structural_coherence, seed, state_vector::text AS state_vector
             FROM universes WHERE world_id = {world.id} AND status IN ('active', 'running') ORDER BY id"
        )
        .select_as::<UniverseRow>()
        .await?;
        if universes.is_empty() {
            continue;
        }
        if std::env::var("WORLDOS_REGULATOR_ENABLED").ok().as_deref() == Some("true") {
            apply_regulator(world.id, &world.axiom, &universes).await;
        }
        let mut ranked: Vec<(f64, i64, f64, f64, i64)> = universes
            .iter()
            .map(|row| {
                let _ = &row.status;
                let state = parse_state(row.state_vector.as_deref());
                let score = priority(row.entropy, zones(&state), settlements(&state), fields(&state));
                (score, row.id, row.entropy, row.structural_coherence, row.seed)
            })
            .collect();
        ranked.sort_by(|left, right| right.0.partial_cmp(&left.0).unwrap_or(std::cmp::Ordering::Equal).then(left.1.cmp(&right.1)));
        if budget > 0 {
            ranked.truncate(budget);
        }
        for (_, id, entropy, stability, seed) in ranked {
            let outcome = advance_universe(id, ticks).await?;
            let tick = outcome_tick(&outcome);
            let status = if outcome.ok {
                "success".to_string()
            } else {
                format!("failed: {}", outcome.error_message.unwrap_or_else(|| "unknown".into()))
            };
            if let Some((category, description)) = orchestration::spark_text(entropy, stability, seed, tick) {
                let _ = record_spark(id, tick, category, description).await;
            }
            results.push((id, status));
        }
    }
    Ok(results)
}

#[derive(FromRow)]
struct WorldRow {
    id: i64,
    axiom: Option<String>,
}

#[derive(FromRow)]
struct UniverseRow {
    id: i64,
    status: String,
    current_tick: i64,
    entropy: f64,
    structural_coherence: f64,
    seed: i64,
    state_vector: Option<String>,
}

fn parse_state(raw: Option<&str>) -> Value {
    raw.and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| json!({}))
}

fn zones(state: &Value) -> usize {
    state.get("zones").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0)
}

fn settlements(state: &Value) -> usize {
    state.pointer("/civilization/settlements").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0)
}

fn fields(state: &Value) -> [f64; 5] {
    let read = |name, default| state.pointer(&format!("/fields/{name}")).and_then(Value::as_f64).unwrap_or(default);
    [read("survival", 0.5), read("power", 0.0), read("wealth", 0.0), read("knowledge", 0.0), read("meaning", 0.0)]
}

fn outcome_tick(outcome: &crate::sim::tick::TickOutcome) -> i64 {
    outcome.snapshot.as_ref().and_then(|snapshot| snapshot.get("tick")).and_then(Value::as_i64).unwrap_or(0)
}

async fn apply_regulator(world_id: i64, axiom: &Option<String>, universes: &[UniverseRow]) {
    let count = universes.len() as f64;
    let mean = |pick: fn(&Value) -> f64| {
        universes.iter().map(|row| pick(&parse_state(row.state_vector.as_deref()))).sum::<f64>() / count
    };
    let axioms = axiom.as_deref().and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| json!({}));
    let regulation = orchestration::regulate(
        &axioms,
        mean(|state| state.get("entropy").and_then(Value::as_f64).unwrap_or(0.5)),
        mean(|state| state.get("innovation").and_then(Value::as_f64).unwrap_or(0.1)),
        mean(|state| state.get("stability_index").and_then(Value::as_f64).unwrap_or(0.5)),
        mean(|state| state.get("population").and_then(Value::as_f64).unwrap_or(100.0)),
    );
    if regulation.axioms.is_empty() {
        return;
    }
    let mut merged = axioms.as_object().cloned().unwrap_or_default();
    for (key, value) in &regulation.axioms {
        merged.insert(key.clone(), value.clone());
    }
    let stored = Value::Object(merged).to_string();
    if db::query!("UPDATE worlds SET axiom = {stored}::json, updated_at = CURRENT_TIMESTAMP WHERE id = {world_id}")
        .update()
        .await
        .is_err()
    {
        tracing::warn!(world_id, "regulator could not store the new axioms");
    }
    if regulation.paradox > 0.3 {
        for row in universes {
            let mut state = parse_state(row.state_vector.as_deref());
            if let Some(object) = state.as_object_mut() {
                let entropy = object.get("entropy").and_then(Value::as_f64).unwrap_or(0.0);
                let trauma = object.get("trauma").and_then(Value::as_f64).unwrap_or(0.0);
                object.insert("entropy".into(), json!((entropy + 0.15).min(1.0)));
                object.insert("trauma".into(), json!(trauma + 0.2));
            }
            let text = state.to_string();
            let id = row.id;
            let _ = db::query!("UPDATE universes SET state_vector = {text}::json WHERE id = {id}").update().await;
        }
    }
    if let Some(description) = regulation.chronicle {
        let universe_id = universes[0].id;
        let tick = universes[0].current_tick;
        let payload = json!({"action": "legacy_event", "description": description}).to_string();
        let _ = db::query!(
            "INSERT INTO chronicles (universe_id, from_tick, to_tick, type, content, raw_payload, created_at, updated_at)
             VALUES ({universe_id}, {tick}, {tick}, 'myth', {description}, {payload}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await;
    }
}

async fn record_spark(universe_id: i64, tick: i64, category: &str, description: &str) -> laravel::Result<()> {
    let facts = json!({"type": "evolutionary_spark", "description": description, "potency": 0.9}).to_string();
    db::query!(
        "INSERT INTO historical_facts (universe_id, tick, category, actors, facts, created_at, updated_at)
         VALUES ({universe_id}, {tick}, {category}, '[]'::json, {facts}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn scheduled_pulse() -> laravel::Result<()> {
    let _ = pulse_autonomic(1).await?;
    Ok(())
}
