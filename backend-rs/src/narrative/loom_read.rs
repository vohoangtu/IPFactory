//! Các route Narrative Loom đọc Postgres: chronicle, character, world snapshot, omen.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct IdRow {
    id: i64,
}

pub async fn chronicles(universe_id: i64, world_id: i64, page: i64, limit: i64) -> laravel::Result<Value> {
    let page = page.max(1);
    let limit = limit.clamp(1, 200);
    let total = db::query!(
        "SELECT COUNT(*)::bigint AS id FROM chronicles c
         LEFT JOIN universes u ON u.id = c.universe_id
         WHERE ({universe_id} = 0 OR c.universe_id = {universe_id})
           AND ({world_id} = 0 OR u.world_id = {world_id})"
    )
    .select_one_as::<IdRow>()
    .await?
    .map(|row| row.id)
    .unwrap_or(0);
    let offset = (page - 1) * limit;
    let last_page = ((total + limit - 1) / limit).max(1);
    #[derive(FromRow)]
    struct Row {
        id: i64,
        universe_id: i64,
        from_tick: i64,
        to_tick: Option<i64>,
        kind: String,
        content: String,
    }
    let rows = db::query!(
        "SELECT c.id, c.universe_id, c.from_tick, c.to_tick, c.type AS kind, COALESCE(c.content, '') AS content
         FROM chronicles c
         LEFT JOIN universes u ON u.id = c.universe_id
         WHERE ({universe_id} = 0 OR c.universe_id = {universe_id})
           AND ({world_id} = 0 OR u.world_id = {world_id})
         ORDER BY c.from_tick, c.id
         LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<Row>()
    .await?;
    Ok(json!({
        "data": rows.into_iter().map(|row| json!({
            "id": row.id,
            "universe_id": row.universe_id,
            "from_tick": row.from_tick,
            "to_tick": row.to_tick,
            "type": row.kind,
            "content": row.content,
        })).collect::<Vec<_>>(),
        "current_page": page,
        "last_page": last_page,
        "total": total,
        "per_page": limit,
    }))
}

pub async fn character(id: i64) -> laravel::Result<Option<Value>> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        universe_id: i64,
        name: String,
        archetype: String,
        fate_tags: Option<String>,
        biography: Option<String>,
    }
    let row = db::query!(
        "SELECT id, universe_id, name, archetype, fate_tags::text AS fate_tags, biography
         FROM legendary_agents WHERE id = {id}"
    )
    .select_one_as::<Row>()
    .await;
    let Ok(Some(row)) = row else {
        return Ok(None);
    };
    Ok(Some(json!({
        "id": row.id,
        "name": row.name,
        "archetype": row.archetype,
        "universe_id": row.universe_id,
        "is_transcendental": false,
        "is_isekai": false,
        "psychology": {
            "virtues": {},
            "vices": {},
            "alignment": "Vô thần",
            "heresy_score": 0,
            "fate_tags": parse(row.fate_tags.as_deref()),
        },
        "stats": {"power_level": 0, "influence_score": 0, "soul_metadata": {}},
        "biography": row.biography,
        "visual_dna": {},
    })))
}

pub async fn world_snapshot(world_id: i64) -> laravel::Result<Option<Value>> {
    #[derive(FromRow)]
    struct WorldRow {
        id: i64,
        global_tick: i64,
    }
    let world = db::query!("SELECT id, global_tick FROM worlds WHERE id = {world_id}")
        .select_one_as::<WorldRow>()
        .await?;
    let Some(world) = world else {
        return Ok(None);
    };
    #[derive(FromRow)]
    struct UniverseRow {
        id: i64,
        entropy: f64,
        structural_coherence: f64,
        state_vector: Option<String>,
    }
    let universes = db::query!(
        "SELECT id, entropy, structural_coherence, state_vector::text AS state_vector
         FROM universes WHERE world_id = {world_id} ORDER BY id"
    )
    .select_as::<UniverseRow>()
    .await
    .unwrap_or_default();
    Ok(Some(json!({
        "world_id": world.id,
        "global_tick": world.global_tick,
        "is_chaotic_timeline": false,
        "universes": universes.into_iter().map(|row| {
            let state = parse(row.state_vector.as_deref());
            json!({
                "universe_id": row.id,
                "name": format!("Universe {}", row.id),
                "entropy": row.entropy,
                "structural_coherence": row.structural_coherence,
                "is_chaotic": false,
                "observer_effect_intensity": 0,
                "active_demiurges": 0,
                "state_vector_summary": {
                    "zones_count": state.get("zones").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0),
                    "axioms": state.get("axioms").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0),
                    "scars": state.get("scars").and_then(Value::as_array).map(|items| items.len()).unwrap_or(0),
                }
            })
        }).collect::<Vec<_>>(),
    })))
}

pub async fn omen(universe_id: i64) -> laravel::Result<Option<Value>> {
    #[derive(FromRow)]
    struct UniverseRow {
        id: i64,
        name: Option<String>,
        current_tick: i64,
        epoch: i32,
        entropy: f64,
        structural_coherence: f64,
        axioms: Option<String>,
        state_vector: Option<String>,
    }
    let universe = db::query!(
        "SELECT id, name, current_tick, epoch, entropy, structural_coherence,
                axioms::text AS axioms, state_vector::text AS state_vector
         FROM universes WHERE id = {universe_id}"
    )
    .select_one_as::<UniverseRow>()
    .await?;
    let Some(universe) = universe else {
        return Ok(None);
    };
    #[derive(FromRow)]
    struct History {
        to_tick: Option<i64>,
        kind: String,
        content: String,
    }
    let history = db::query!(
        "SELECT to_tick, type AS kind, COALESCE(content, '') AS content
         FROM chronicles WHERE universe_id = {universe_id}
           AND COALESCE(content, '') NOT ILIKE '%APIConnectionError%'
         ORDER BY from_tick DESC LIMIT 15"
    )
    .select_as::<History>()
    .await
    .unwrap_or_default();
    #[derive(FromRow)]
    struct ActorRow {
        id: i64,
        name: String,
        archetype: String,
    }
    let actors = db::query!(
        "SELECT id, name, archetype FROM actors
         WHERE universe_id = {universe_id} AND is_alive IS TRUE
         ORDER BY id LIMIT 5"
    )
    .select_as::<ActorRow>()
    .await
    .unwrap_or_default();
    let state = parse(universe.state_vector.as_deref());
    Ok(Some(json!({
        "universe_id": universe.id,
        "universe_name": universe.name,
        "current_tick": universe.current_tick,
        "current_epoch": universe.epoch,
        "metrics": {"entropy": universe.entropy, "stability": universe.structural_coherence},
        "axioms": parse(universe.axioms.as_deref()),
        "recent_history": history.into_iter().map(|row| json!({
            "tick": row.to_tick,
            "type": row.kind,
            "summary": row.content,
        })).collect::<Vec<_>>(),
        "top_actors": actors.into_iter().map(|row| json!({
            "id": row.id,
            "name": row.name,
            "archetype": row.archetype,
        })).collect::<Vec<_>>(),
        "world_fields": state.get("fields").cloned().unwrap_or_else(|| json!({})),
    })))
}

fn parse(raw: Option<&str>) -> Value {
    raw.and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| json!({}))
}
