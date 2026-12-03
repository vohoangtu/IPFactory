//! Phase ý kiến opt-in. Không chạy khi universe không khai `social.model`,
//! nên Advance hiện có không đổi snapshot kernel.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use crate::realtime::publish_frame;
use crate::sim::grpc::proto;

#[derive(Clone, Debug)]
pub struct SocialConfig {
    pub model: String,
    pub topic: String,
    pub epsilon: f64,
    pub probability: f64,
}

pub fn configured_model(axioms: &Value) -> Option<SocialConfig> {
    let social = axioms.get("social")?;
    let model = social.get("model").and_then(Value::as_str)?.to_string();
    if !matches!(model.as_str(), "degroot" | "hegselmann_krause" | "hk" | "independent_cascade" | "ic") {
        return None;
    }
    Some(SocialConfig {
        model,
        topic: social.get("topic").and_then(Value::as_str).unwrap_or("stance").to_string(),
        epsilon: social.get("epsilon").and_then(Value::as_f64).unwrap_or(0.2),
        probability: social.get("probability").and_then(Value::as_f64).unwrap_or(0.5),
    })
}

pub async fn apply_configured(universe_id: i64, tick: i64) -> laravel::Result<()> {
    #[derive(FromRow)]
    struct Row {
        axioms: Option<String>,
        seed: i64,
    }
    let Some(row) = db::query!("SELECT axioms::text AS axioms, seed FROM universes WHERE id = {universe_id}")
        .select_one_as::<Row>()
        .await?
    else {
        return Ok(());
    };
    let axioms = row.axioms.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok()).unwrap_or_else(|| json!({}));
    let Some(config) = configured_model(&axioms) else {
        return Ok(());
    };
    let _ = run(universe_id, tick, row.seed as u64, &config, &[]).await?;
    Ok(())
}

pub async fn run(universe_id: i64, tick: i64, seed: u64, config: &SocialConfig, seeds: &[i64]) -> laravel::Result<Value> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Actor {
        id: i64,
    }
    let actors = db::query!("SELECT id FROM actors WHERE universe_id = {universe_id} AND is_alive IS TRUE ORDER BY id")
        .select_as::<Actor>()
        .await
        .unwrap_or_default();
    #[derive(FromRow)]
    struct Opinion {
        actor_id: i64,
        value: f64,
    }
    let topic = config.topic.clone();
    let stored = db::query!(
        "SELECT actor_id, value FROM actor_opinions WHERE universe_id = {universe_id} AND topic = {topic}"
    )
    .select_as::<Opinion>()
    .await
    .unwrap_or_default();
    let mut opinions = Vec::new();
    for actor in &actors {
        let value = stored
            .iter()
            .find(|row| row.actor_id == actor.id)
            .map(|row| row.value)
            .unwrap_or(if actor.id % 2 == 0 { 0.8 } else { 0.2 });
        opinions.push(json!({"id": actor.id, "value": value}));
    }
    #[derive(FromRow)]
    struct Edge {
        source_actor_id: i64,
        target_actor_id: i64,
        weight: f64,
    }
    let edges = db::query!(
        "SELECT source_actor_id, target_actor_id, weight FROM actor_relationships WHERE universe_id = {universe_id} ORDER BY id"
    )
    .select_as::<Edge>()
    .await
    .unwrap_or_default();
    let edge_json: Vec<Value> = edges
        .iter()
        .map(|edge| json!({"source": edge.source_actor_id, "target": edge.target_actor_id, "weight": edge.weight}))
        .collect();
    let seed_json: Vec<i64> = if seeds.is_empty() { actors.iter().take(1).map(|actor| actor.id).collect() } else { seeds.to_vec() };
    let graph = json!({"actors": opinions, "edges": edge_json, "seeds": seed_json}).to_string();
    let request = proto::RunSocialPhaseRequest {
        universe_id: universe_id as u64,
        tick: tick.max(0) as u64,
        seed,
        model: config.model.clone(),
        topic: config.topic.clone(),
        epsilon: config.epsilon,
        probability: config.probability,
        graph_json: graph,
    };
    let response = crate::sim::grpc::run_social_phase(request).await.map_err(|err| {
        tracing::warn!(%err, "social phase rpc failed");
        laravel::abort(502)
    })?;
    if !response.ok {
        tracing::warn!(error = %response.error_message, "social phase rejected the graph");
        return Err(laravel::abort(422));
    }
    let body: Value = serde_json::from_str(&response.result_json).unwrap_or_else(|_| json!({}));
    if let Some(rows) = body.get("opinions").and_then(Value::as_array) {
        for row in rows {
            let Some(actor_id) = row.get("id").and_then(Value::as_i64) else { continue };
            let value = row.get("value").and_then(Value::as_f64).unwrap_or(0.5);
            let _ = db::query!(
                "INSERT INTO actor_opinions (universe_id, actor_id, topic, value, updated_tick)
                 VALUES ({universe_id}, {actor_id}, {topic}, {value}, {tick})
                 ON CONFLICT (universe_id, actor_id, topic)
                 DO UPDATE SET value = EXCLUDED.value, updated_tick = EXCLUDED.updated_tick"
            )
            .insert()
            .await;
        }
    }
    let activated = body.get("activated").and_then(Value::as_array).cloned().unwrap_or_default();
    if !activated.is_empty() {
        let source = seed_json.first().copied().unwrap_or(0);
        for item in &activated {
            let Some(target) = item.as_i64() else { continue };
            let payload = json!({"source": source, "target": target, "weight": config.probability, "tick": tick}).to_string();
            let _ = db::query!(
                "INSERT INTO graph_outbox (universe_id, kind, payload, created_at) VALUES ({universe_id}, 'cascade', {payload}::json, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await;
        }
        let _ = crate::sim::evolve::drain_graph_outbox().await;
        let _ = publish_cascade(universe_id, tick, &config.topic, &activated).await;
    }
    Ok(body)
}

pub async fn run_now(universe_id: i64, config: &SocialConfig) -> laravel::Result<Value> {
    #[derive(FromRow)]
    struct Row {
        seed: i64,
        current_tick: i64,
    }
    let row = db::query!("SELECT seed, current_tick FROM universes WHERE id = {universe_id}")
        .select_one_as::<Row>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    run(universe_id, row.current_tick, row.seed as u64, config, &[]).await
}

pub async fn opinion_state(universe_id: i64) -> laravel::Result<Value> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Row {
        actor_id: i64,
        topic: String,
        value: f64,
    }
    let rows = db::query!(
        "SELECT actor_id, topic, value FROM actor_opinions WHERE universe_id = {universe_id} ORDER BY topic, actor_id"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    let values: Vec<f64> = rows.iter().map(|row| row.value).collect();
    let mean = if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 };
    let polarization = if values.is_empty() {
        0.0
    } else {
        values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / values.len() as f64
    };
    Ok(json!({
        "data": rows.iter().map(|row| json!({"actor_id": row.actor_id, "topic": row.topic, "value": row.value})).collect::<Vec<_>>(),
        "polarization": polarization,
    }))
}

pub async fn enqueue_post(universe_id: i64, actor_id: i64, topic: &str, brief: &str) -> laravel::Result<i64> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Id { id: i64 }
    let row = db::query!(
        "INSERT INTO social_posts (universe_id, actor_id, topic, brief, status, created_at)
         VALUES ({universe_id}, {actor_id}, {topic}, {brief}, 'queued', CURRENT_TIMESTAMP) RETURNING id"
    )
    .select_one_as::<Id>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(row.id)
}

async fn ensure_tables() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE IF NOT EXISTS actor_opinions (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            actor_id bigint NOT NULL,
            topic varchar(64) NOT NULL,
            value double precision NOT NULL,
            updated_tick bigint NOT NULL
        )"
    )
    .insert()
    .await?;
    let _ = db::query!(
        "CREATE UNIQUE INDEX IF NOT EXISTS actor_opinions_topic ON actor_opinions (universe_id, actor_id, topic)"
    )
    .insert()
    .await;
    db::query!(
        "CREATE TABLE IF NOT EXISTS social_posts (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            actor_id bigint NOT NULL,
            topic varchar(64) NOT NULL,
            brief text NULL,
            status varchar(32) NOT NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    Ok(())
}

async fn publish_cascade(universe_id: i64, tick: i64, topic: &str, activated: &[Value]) -> Result<(), String> {
    let Ok(base) = std::env::var("CENTRIFUGO_URL") else { return Ok(()) };
    if base.trim().is_empty() {
        return Ok(());
    }
    let key = std::env::var("CENTRIFUGO_API_KEY").unwrap_or_default();
    let data = json!({
        "type": "social.cascaded",
        "universe_id": universe_id,
        "tick": tick,
        "topic": topic,
        "activated": activated,
    });
    let body = publish_frame(&format!("universes:{universe_id}"), &data);
    laravel::http::client::post(format!("{}/api", base.trim_end_matches('/')))
        .header("X-API-Key", &key)
        .header("X-Centrifugo-Error-Mode", "any")
        .body(body, "application/json")
        .send()
        .await
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_social_config_stays_out_of_the_tick() {
        assert!(configured_model(&json!({})).is_none());
        assert!(configured_model(&json!({"social": {"model": "degroot"}})).is_some());
    }
}
