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
    pub max_steps: u32,
    pub convergence: f64,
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
        max_steps: social.get("max_steps").and_then(Value::as_u64).unwrap_or(1).clamp(1, 64) as u32,
        convergence: social.get("convergence").and_then(Value::as_f64).unwrap_or(0.0),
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
        max_steps: config.max_steps.max(1),
        convergence: config.convergence,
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
    let polarization = body.get("polarization").and_then(Value::as_f64).unwrap_or(0.0);
    let _ = db::query!(
        "INSERT INTO social_samples (universe_id, tick, topic, polarization, created_at)
         VALUES ({universe_id}, {tick}, {topic}, {polarization}, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await;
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
            content text NULL,
            task_id varchar(128) NULL,
            status varchar(32) NOT NULL,
            attempts integer NOT NULL DEFAULT 0,
            next_attempt_at timestamp NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    let _ = db::query!("ALTER TABLE social_posts ADD COLUMN IF NOT EXISTS content text").insert().await;
    let _ = db::query!("ALTER TABLE social_posts ADD COLUMN IF NOT EXISTS task_id varchar(128)").insert().await;
    let _ = db::query!("ALTER TABLE social_posts ADD COLUMN IF NOT EXISTS attempts integer NOT NULL DEFAULT 0").insert().await;
    let _ = db::query!("ALTER TABLE social_posts ADD COLUMN IF NOT EXISTS next_attempt_at timestamp").insert().await;
    db::query!(
        "CREATE TABLE IF NOT EXISTS social_samples (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            tick bigint NOT NULL,
            topic varchar(64) NOT NULL,
            polarization double precision NOT NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn list_posts(universe_id: i64) -> laravel::Result<Value> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Row {
        id: i64,
        actor_id: i64,
        topic: String,
        brief: Option<String>,
        content: Option<String>,
        status: String,
    }
    let rows = db::query!(
        "SELECT id, actor_id, topic, brief, content, status FROM social_posts WHERE universe_id = {universe_id} ORDER BY id DESC LIMIT 50"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    Ok(json!({
        "data": rows.iter().map(|row| json!({
            "id": row.id,
            "actor_id": row.actor_id,
            "topic": row.topic,
            "brief": row.brief,
            "content": row.content,
            "status": row.status,
        })).collect::<Vec<_>>(),
    }))
}

pub async fn list_samples(universe_id: i64) -> laravel::Result<Value> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Row {
        tick: i64,
        topic: String,
        polarization: f64,
    }
    let rows = db::query!(
        "SELECT tick, topic, polarization FROM social_samples WHERE universe_id = {universe_id} ORDER BY tick, id"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    Ok(json!({
        "data": rows.iter().map(|row| json!({"tick": row.tick, "topic": row.topic, "polarization": row.polarization})).collect::<Vec<_>>(),
    }))
}

/// Gửi hàng `queued` sang Loom. Cùng `task_id` cho một bài nên webhook ghi một lần.
pub async fn dispatch_social_posts() -> laravel::Result<u32> {
    ensure_tables().await?;
    let loom = std::env::var("LOOM_URL").unwrap_or_default();
    if loom.trim().is_empty() {
        return Ok(0);
    }
    #[derive(FromRow)]
    struct Row {
        id: i64,
        universe_id: i64,
        topic: String,
        brief: Option<String>,
        attempts: i32,
    }
    let rows = db::query!(
        "SELECT id, universe_id, topic, brief, attempts FROM social_posts
         WHERE status = 'queued' AND (next_attempt_at IS NULL OR next_attempt_at <= CURRENT_TIMESTAMP)
         ORDER BY id LIMIT 10"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    let mut sent = 0u32;
    for row in rows {
        let id = row.id;
        let _ = db::query!("UPDATE social_posts SET status = 'sending', attempts = attempts + 1 WHERE id = {id} AND status = 'queued'")
            .update()
            .await;
        let task_id = format!("social-post-{id}");
        #[derive(FromRow)]
        struct World { world_id: i64 }
        let universe_id = row.universe_id;
        let world_id = db::query!("SELECT world_id FROM universes WHERE id = {universe_id}")
            .select_one_as::<World>()
            .await
            .ok()
            .flatten()
            .map(|item| item.world_id)
            .unwrap_or(0);
        let payload = json!({
            "task_id": task_id,
            "social_post_id": id,
            "world_id": world_id,
            "universe_id": row.universe_id,
            "topic": row.topic,
            "brief": row.brief,
        })
        .to_string();
        let url = format!("{}/social/posts", loom.trim_end_matches('/'));
        let response = laravel::http::client::post(url)
            .header("content-type", "application/json")
            .body(payload, "application/json")
            .send()
            .await;
        match response {
            Ok(response) if response.successful() => {
                let _ = db::query!(
                    "UPDATE social_posts SET status = 'dispatched', task_id = {task_id} WHERE id = {id} AND status = 'sending'"
                )
                .update()
                .await;
                sent += 1;
            }
            _ => {
                let wait = (1i64 << row.attempts.min(6)).min(60);
                let _ = db::query!(
                    "UPDATE social_posts SET status = 'queued', next_attempt_at = CURRENT_TIMESTAMP + make_interval(secs => {wait}) WHERE id = {id}"
                )
                .update()
                .await;
            }
        }
    }
    Ok(sent)
}

pub async fn write_post_from_loom(post_id: i64, content: &str) -> laravel::Result<Option<i64>> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct Row {
        universe_id: i64,
        status: String,
        content: Option<String>,
        topic: String,
    }
    let Some(row) = db::query!("SELECT universe_id, status, content, topic FROM social_posts WHERE id = {post_id}")
        .select_one_as::<Row>()
        .await?
    else {
        return Ok(None);
    };
    if row.status == "written" && row.content.as_deref() == Some(content) {
        return Ok(Some(row.universe_id));
    }
    let topic = row.topic.clone();
    db::query!("UPDATE social_posts SET content = {content}, status = 'written' WHERE id = {post_id}")
        .update()
        .await?;
    let _ = publish_post(row.universe_id, post_id, &topic, content).await;
    Ok(Some(row.universe_id))
}

async fn publish_post(universe_id: i64, post_id: i64, topic: &str, content: &str) -> Result<(), String> {
    let data = json!({
        "id": format!("social-post-{post_id}"),
        "type": "social.post_written",
        "tick": 0,
        "universe_id": universe_id,
        "world_id": null,
        "severity": "notable",
        "occurred_at": "1970-01-01T00:00:00Z",
        "payload": {"post_id": post_id, "topic": topic, "content": content},
    });
    publish_social(universe_id, &data).await
}

async fn publish_cascade(universe_id: i64, tick: i64, topic: &str, activated: &[Value]) -> Result<(), String> {
    let data = json!({
        "id": format!("social-cascade-{universe_id}-{tick}"),
        "type": "social.cascaded",
        "tick": tick,
        "universe_id": universe_id,
        "world_id": null,
        "severity": "info",
        "occurred_at": "1970-01-01T00:00:00Z",
        "payload": {"topic": topic, "activated": activated},
    });
    publish_social(universe_id, &data).await
}

async fn publish_social(universe_id: i64, data: &Value) -> Result<(), String> {
    let Ok(base) = std::env::var("CENTRIFUGO_URL") else { return Ok(()) };
    if base.trim().is_empty() {
        return Ok(());
    }
    let key = std::env::var("CENTRIFUGO_API_KEY").unwrap_or_default();
    let body = publish_frame(&format!("universes:{universe_id}"), data);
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
