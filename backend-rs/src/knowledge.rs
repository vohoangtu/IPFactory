//! Wiki: axiom registry, actor search, and parallel identity.
//! Registry is the same `axioms.json` the PHP `AxiomRegistry` reads.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

pub fn axioms() -> Value {
    serde_json::from_str::<Value>(include_str!("../resources/axioms.json"))
        .ok()
        .and_then(|body| body.get("axioms").cloned())
        .unwrap_or_else(|| json!([]))
}

pub fn find_axiom(id: &str) -> Option<Value> {
    axioms().as_array()?.iter().find(|item| item["id"] == id).cloned()
}

pub async fn search(universe_id: i64, query: &str) -> laravel::Result<Value> {
    if query.trim().chars().count() < 2 {
        return Ok(json!([]));
    }
    let pattern = format!("%{}%", query.trim().replace('%', "\\%"));
    let actors = db::query!(
        "SELECT id, name, archetype, metrics::text AS metrics
         FROM actors WHERE universe_id = {universe_id} AND name ILIKE {pattern}
         ORDER BY id LIMIT 5"
    )
    .select_as::<ActorHit>()
    .await
    .unwrap_or_default();
    let chronicles = db::query!(
        "SELECT id, from_tick, COALESCE(content, '') AS content
         FROM chronicles WHERE universe_id = {universe_id} AND content ILIKE {pattern}
         ORDER BY from_tick DESC LIMIT 5"
    )
    .select_as::<ChronicleHit>()
    .await
    .unwrap_or_default();
    let needle = query.trim().to_lowercase();
    let axioms = axioms()
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|item| {
            item["name"].as_str().unwrap_or("").to_lowercase().contains(&needle)
                || item["id"].as_str().unwrap_or("").to_lowercase().contains(&needle)
        })
        .take(5)
        .map(|mut item| {
            if let Some(object) = item.as_object_mut() {
                object.insert("drift_summary".into(), json!({"status": "stable", "drift": 0}));
            }
            item
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "actors": actors.into_iter().map(|row| {
            let metrics = row.metrics.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok()).unwrap_or_else(|| json!({}));
            let relations = metrics.get("relations").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0);
            json!({"id": row.id, "name": row.name, "role": row.archetype, "metrics": metrics, "relationship_count": relations})
        }).collect::<Vec<_>>(),
        "chronicles": chronicles.into_iter().map(|row| json!({"id": row.id, "tick": row.from_tick, "title": row.content})).collect::<Vec<_>>(),
        "axioms": axioms,
        "metadata": {"universe_id": universe_id}
    }))
}

pub async fn actor(universe_id: i64, actor_id: i64) -> laravel::Result<Option<Value>> {
    let row = db::query!(
        "SELECT id, universe_id, name, archetype, biography, is_alive
         FROM actors WHERE id = {actor_id} AND universe_id = {universe_id}"
    )
    .select_one_as::<ActorPage>()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let parallel = resolve(actor_id).await?;
    Ok(Some(json!({
        "actor": {
            "id": row.id,
            "universe_id": row.universe_id,
            "name": row.name,
            "archetype": row.archetype,
            "biography": row.biography,
            "is_alive": row.is_alive,
        },
        "parallel_versions": parallel,
    })))
}

pub async fn resolve(actor_id: i64) -> laravel::Result<Vec<Value>> {
    let Some(seed) = db::query!("SELECT id, name FROM actors WHERE id = {actor_id}")
        .select_one_as::<Named>()
        .await?
    else {
        return Ok(vec![]);
    };
    let _ = seed.id;
    let name = seed.name;
    let rows = db::query!(
        "SELECT id, universe_id, name, archetype, is_alive FROM actors WHERE name = {name} ORDER BY id"
    )
    .select_as::<Identity>()
    .await
    .unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|row| {
            json!({
                "universe_id": row.universe_id.to_string(),
                "actor_id": row.id.to_string(),
                "name": row.name,
                "role": row.archetype,
                "similarity_score": 1.0,
                "status": if row.is_alive { "active" } else { "dormant" },
            })
        })
        .collect())
}

#[derive(FromRow)]
struct ActorHit {
    id: i64,
    name: String,
    archetype: String,
    metrics: Option<String>,
}

#[derive(FromRow)]
struct ChronicleHit {
    id: i64,
    from_tick: i64,
    content: String,
}

#[derive(FromRow)]
struct ActorPage {
    id: i64,
    universe_id: i64,
    name: String,
    archetype: String,
    biography: Option<String>,
    is_alive: bool,
}

#[derive(FromRow)]
struct Named {
    id: i64,
    name: String,
}

#[derive(FromRow)]
struct Identity {
    id: i64,
    universe_id: i64,
    name: String,
    archetype: String,
    is_alive: bool,
}
