//! Hiệu ứng sau advance mà PHP gắn vào `UniverseSimulationPulsed`.
//!
//! `StagnationDetectorListener` và `CorrectionAction` có hiệu ứng DB rõ: khi entropy và
//! stability gần như không đổi sau 10 tick, tăng `entropy_rate` và `volatility`, rồi ghi myth.
//! Psychology, SocialGraph và Institutions gọi service lớn (tiến hóa actor, Neo4j, ngoại giao).
//! Những service đó không có một bản ghi đầu ra cố định để đối chiếu trong repo, nên chưa
//! được giả lập bằng mảng rỗng.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use crate::projectors::{inertia_shock, is_stagnant};

pub async fn correct_stagnation(universe_id: i64, world_id: i64, tick: i64, entropy: f64, stability: f64) -> laravel::Result<()> {
    if tick < 10 {
        return Ok(());
    }
    #[derive(FromRow)]
    struct Prev {
        entropy: Option<f64>,
        stability_index: Option<f64>,
    }
    let previous = db::query!(
        "SELECT entropy::float8 AS entropy, stability_index::float8 AS stability_index
         FROM universe_snapshots WHERE universe_id = {universe_id} AND tick = {tick} - 10"
    )
    .select_one_as::<Prev>()
    .await?;
    let Some(previous) = previous else {
        return Ok(());
    };
    let delta_entropy = (entropy - previous.entropy.unwrap_or(0.0)).abs();
    let delta_stability = (stability - previous.stability_index.unwrap_or(0.0)).abs();
    if !is_stagnant(delta_entropy, delta_stability) {
        return Ok(());
    }
    #[derive(FromRow)]
    struct AxiomRow {
        axiom: Option<String>,
    }
    let stored = db::query!("SELECT axiom::text AS axiom FROM worlds WHERE id = {world_id}")
        .select_one_as::<AxiomRow>()
        .await?
        .and_then(|row| row.axiom)
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| json!({}));
    let rate = stored.get("entropy_rate").and_then(Value::as_f64).unwrap_or(1.0);
    let volatility = stored.get("volatility").and_then(Value::as_f64).unwrap_or(0.1);
    let (next_rate, next_volatility, message) = inertia_shock(rate, volatility);
    let mut axioms = stored.as_object().cloned().unwrap_or_default();
    axioms.insert("entropy_rate".into(), json!(next_rate));
    axioms.insert("volatility".into(), json!(next_volatility));
    let text = Value::Object(axioms).to_string();
    db::query!("UPDATE worlds SET axiom = {text}::json, updated_at = CURRENT_TIMESTAMP WHERE id = {world_id}")
        .update()
        .await?;
    let payload = json!({"action": "legacy_event", "description": message}).to_string();
    db::query!(
        "INSERT INTO chronicles (universe_id, from_tick, to_tick, type, content, importance, raw_payload, created_at, updated_at)
         VALUES ({universe_id}, {tick}, {tick}, 'myth', {message}, 0.6, {payload}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}
