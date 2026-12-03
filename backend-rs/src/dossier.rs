//! Actor detail, events, and decisions. JSON matches the WorldOS resources.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use crate::sim::shape::dominant_trait;

pub async fn show_actor(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    let events = events(id).await?;
    let recent: Vec<Value> = events.into_iter().take(5).collect();
    let mut body = summary(&row);
    body["biography"] = json!(row.biography);
    body["traits"] = parse(row.traits.as_deref());
    body["metrics"] = parse(row.metrics.as_deref());
    body["stats"] = json!({});
    body["capabilities"] = json!([]);
    body["vitality"] = json!({});
    body["supreme_entity"] = Value::Null;
    body["recent_events"] = json!(recent);
    Ok(Some(body))
}

pub async fn events(id: i64) -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, tick, event_type, context::text AS context
         FROM actor_events WHERE actor_id = {id} ORDER BY tick, id"
    )
    .select_as::<EventRow>()
    .await
    .unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|row| {
            let context = parse(row.context.as_deref());
            let summary = context
                .get("summary")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| row.event_type.replace('_', " "));
            json!({"id": row.id, "tick": row.tick, "type": row.event_type, "summary": summary, "context": context})
        })
        .collect())
}

pub async fn decisions(id: i64) -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, actor_id, universe_id, tick, action_type, utility_score,
                reasoning, confidence, impact::text AS impact, context_snapshot::text AS context_snapshot
         FROM agent_decisions WHERE actor_id = {id} ORDER BY tick DESC LIMIT 50"
    )
    .select_as::<DecisionRow>()
    .await
    .unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|row| {
            let summary = row.reasoning.clone().filter(|text| !text.is_empty()).unwrap_or_else(|| row.action_type.replace('_', " "));
            json!({
                "id": row.id,
                "actor_id": row.actor_id,
                "universe_id": row.universe_id,
                "tick": row.tick,
                "action_type": row.action_type,
                "summary": summary,
                "utility_score": row.utility_score,
                "confidence": row.confidence.unwrap_or(0.0),
                "impact": parse(row.impact.as_deref()),
                "context_snapshot": parse(row.context_snapshot.as_deref()),
            })
        })
        .collect())
}

async fn load(id: i64) -> laravel::Result<Option<ActorRow>> {
    db::query!(
        "SELECT a.id, a.universe_id, a.name, a.archetype, a.traits::text AS traits, a.is_alive,
                a.life_stage, a.birth_tick, a.death_tick, a.metrics::text AS metrics, a.biography,
                (SELECT d.reasoning FROM agent_decisions d WHERE d.actor_id = a.id ORDER BY d.tick DESC LIMIT 1) AS last_decision
         FROM actors a WHERE a.id = {id}"
    )
    .select_one_as::<ActorRow>()
    .await
}

fn summary(row: &ActorRow) -> Value {
    let traits = parse(row.traits.as_deref());
    let metrics = parse(row.metrics.as_deref());
    let influence = metrics.get("influence").and_then(Value::as_f64).unwrap_or(0.0);
    json!({
        "id": row.id,
        "universe_id": row.universe_id,
        "name": row.name,
        "role": if row.archetype.is_empty() { "Unknown role" } else { row.archetype.as_str() },
        "archetype": row.archetype,
        "influence": influence,
        "alignment": dominant_trait(&traits).unwrap_or_else(|| if row.is_alive { "Adaptive".into() } else { "Dormant".into() }),
        "last_decision": row.last_decision.clone().filter(|text| !text.is_empty()).unwrap_or_else(|| "No recent decision recorded.".into()),
        "is_alive": row.is_alive,
        "life_stage": row.life_stage,
        "birth_tick": row.birth_tick.unwrap_or(0),
        "death_tick": row.death_tick,
    })
}

fn parse(raw: Option<&str>) -> Value {
    raw.and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| json!({}))
}

#[derive(FromRow)]
struct ActorRow {
    id: i64,
    universe_id: i64,
    name: String,
    archetype: String,
    traits: Option<String>,
    is_alive: bool,
    life_stage: Option<String>,
    birth_tick: Option<i64>,
    death_tick: Option<i64>,
    metrics: Option<String>,
    biography: Option<String>,
    last_decision: Option<String>,
}

#[derive(FromRow)]
struct EventRow {
    id: i64,
    tick: i64,
    event_type: String,
    context: Option<String>,
}

#[derive(FromRow)]
struct DecisionRow {
    id: i64,
    actor_id: i64,
    universe_id: i64,
    tick: i32,
    action_type: String,
    utility_score: f64,
    reasoning: Option<String>,
    confidence: Option<f64>,
    impact: Option<String>,
    context_snapshot: Option<String>,
}
