//! Các route observatory, fork và APEX mà frontend đang gọi.
//! Số liệu lấy từ hàng `universes`. Bảng phụ không có thì trả mảng rỗng đúng kiểu.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct UniverseRow {
    id: i64,
    world_id: i64,
    name: Option<String>,
    status: String,
    current_tick: i64,
    epoch: i32,
    entropy: f64,
    structural_coherence: f64,
}

pub async fn forks(id: i64) -> laravel::Result<Vec<Value>> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        parent_universe_id: Option<i64>,
        name: Option<String>,
        status: String,
        forked_at_tick: Option<i64>,
        current_tick: i64,
        created_at: Option<String>,
    }
    let rows = db::query!(
        "SELECT id, parent_universe_id, name, status, forked_at_tick, current_tick, created_at::text AS created_at
         FROM universes WHERE parent_universe_id = {id} ORDER BY forked_at_tick DESC NULLS LAST, id DESC"
    )
    .select_as::<Row>()
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let tick = row.forked_at_tick.unwrap_or(row.current_tick);
            json!({
                "id": row.id,
                "universe_id": row.parent_universe_id,
                "name": row.name.clone().unwrap_or_default(),
                "label": row.name.unwrap_or_else(|| format!("Branch {}", row.id)),
                "status": row.status,
                "divergence_tick": tick,
                "forked_at_tick": tick,
                "current_tick": row.current_tick,
                "created_at": row.created_at,
            })
        })
        .collect())
}

pub async fn fork(id: i64, tick: i64, name: Option<&str>) -> laravel::Result<Option<Value>> {
    let Some(parent) = load(id).await? else {
        return Ok(None);
    };
    let branch_name = name
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Fork of {}", parent.name.unwrap_or_else(|| format!("Universe {id}"))));
    #[derive(FromRow)]
    struct IdRow {
        id: i64,
    }
    let created = db::query!(
        "INSERT INTO universes
            (world_id, parent_universe_id, name, status, current_tick, epoch, entropy, structural_coherence,
             state_vector, axioms, kernel_genome, seed, forked_at_tick, created_at, updated_at)
         SELECT world_id, {id}, {branch_name}, 'active', {tick}, epoch, entropy, structural_coherence,
                state_vector, axioms, kernel_genome, seed, {tick}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
         FROM universes WHERE id = {id}
         RETURNING id"
    )
    .select_one_as::<IdRow>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(Some(json!({
        "ok": true,
        "child_universe_id": created.id,
        "data": {
            "child_universe_id": created.id,
            "branch": {
                "id": created.id,
                "universe_id": id,
                "name": branch_name,
                "label": branch_name,
                "status": "active",
                "divergence_tick": tick,
                "forked_at_tick": tick,
                "current_tick": tick,
                "created_at": Value::Null,
            }
        }
    })))
}

pub async fn compare(id: i64, branch_id: i64) -> laravel::Result<Option<Value>> {
    let Some(source) = load(id).await? else {
        return Ok(None);
    };
    let Some(branch) = load(branch_id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "universe_id": id,
        "branch_id": branch_id,
        "source": side(&source),
        "branch": side(&branch),
        "tick_span": (branch.current_tick - source.current_tick).abs(),
        "deltas": {"entropy": branch.entropy - source.entropy, "stability": branch.structural_coherence - source.structural_coherence},
    })))
}

pub async fn feed(id: i64) -> laravel::Result<Value> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        kind: String,
        from_tick: i64,
        to_tick: Option<i64>,
        content: String,
    }
    let rows = db::query!(
        "SELECT id, type AS kind, from_tick, to_tick, COALESCE(content, '') AS content
         FROM chronicles WHERE universe_id = {id} ORDER BY from_tick DESC LIMIT 50"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    let data: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            json!({
                "id": format!("chronicle-{}", row.id),
                "kind": "chronicle",
                "type": row.kind,
                "tick": row.to_tick.unwrap_or(row.from_tick),
                "universe_id": id,
                "severity": "info",
                "occurred_at": "",
                "payload": {"summary": row.content},
            })
        })
        .collect();
    let count = data.len() as i64;
    Ok(json!({"data": data, "meta": {"count": count, "next_before_tick": Value::Null}}))
}

pub async fn reality(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(pulse_body(&row)))
}

pub async fn wavefunction(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    let collapse = (row.entropy / 1.5).clamp(0.0, 1.0);
    Ok(Some(json!({
        "universe_id": row.id,
        "tick": row.current_tick,
        "wavefunction": {
            "entropy": row.entropy,
            "stability_index": row.structural_coherence,
            "information_density": row.entropy * row.structural_coherence,
            "active_attractor": "none",
            "collapse_probability": collapse,
            "fields": {},
            "pressures": {},
        },
        "causal_topology": {"ancestor_ids": [], "residual_seeds": [], "inherited_attractor": "none"},
        "autopoiesis": {"enabled": false, "entropy_threshold": 0.8, "mutation_history_size": 0, "last_mutation_vector": Value::Null},
    })))
}

pub async fn mass(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    let mass = row.entropy * 10.0;
    let risk = if mass > 8.0 { "CRITICAL" } else if mass > 5.0 { "HIGH" } else { "NORMAL" };
    Ok(Some(json!({
        "universe_id": row.id,
        "tick": row.current_tick,
        "informational_mass": mass,
        "information_density": row.entropy,
        "field_contributions": [],
        "singularity_risk": risk,
    })))
}

pub async fn topology(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({"universe_id": row.id, "tick": row.current_tick, "topology": {"nodes": [], "edges": []}})))
}

pub async fn consciousness(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({"universe_id": row.id, "global_resonance": row.structural_coherence, "primary_dimension": "none", "heatmap": []})))
}

pub async fn ascension(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "universe_id": row.id,
        "singularity_probability": (row.entropy / 2.0).clamp(0.0, 1.0),
        "filters": [],
    })))
}

pub async fn delta(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "universe_id": row.id,
        "from_tick": 0,
        "to_tick": row.current_tick,
        "entropy_delta": 0.0,
        "stability_delta": 0.0,
        "tick_span": row.current_tick,
        "metric_deltas": {},
    })))
}

pub async fn bloom() -> laravel::Result<Value> {
    #[derive(FromRow)]
    struct World {
        id: i64,
        name: String,
        base_genre: Option<String>,
    }
    let worlds = db::query!("SELECT id, name, base_genre FROM worlds ORDER BY id")
        .select_as::<World>()
        .await
        .unwrap_or_default();
    let mut items = Vec::new();
    for world in worlds {
        let universes = db::query!(
            "SELECT id, name, status, current_tick, epoch, entropy, structural_coherence
             FROM universes WHERE world_id = {world.id} ORDER BY id"
        )
        .select_as::<UniverseRow>()
        .await
        .unwrap_or_default();
        items.push(json!({
            "id": world.id.to_string(),
            "label": world.name,
            "genre": world.base_genre.unwrap_or_else(|| "unknown".into()),
            "sci": 0,
            "status": "active",
            "universes": universes.into_iter().map(|row| json!({
                "id": row.id.to_string(),
                "label": row.name.unwrap_or_else(|| format!("Universe {}", row.id)),
                "sub": row.status,
                "status": row.status,
                "sci": row.structural_coherence,
                "parentUniverseId": Value::Null,
                "saliency": row.entropy,
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(json!({"id": "multiverse", "label": "WorldOS", "sub": "bloom", "worlds": items}))
}

pub async fn genome(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    let zero = json!({
        "diffusion_rate": 0.0, "entropy_coefficient": 0.0, "mutation_rate": 0.0,
        "attractor_gravity": 0.0, "complexity_bonus": 0.0, "entropy_sink_rate": 0.0,
        "entropy_order_coupling": 0.0, "param_spread": 0.0, "myth_decay_per_tick": 0.0,
        "scar_decay_per_tick": 0.0,
    });
    Ok(Some(json!({
        "left": zero,
        "right": zero,
        "left_label": row.name.unwrap_or_else(|| format!("Universe {id}")),
        "right_label": "default",
    })))
}

pub async fn psyche(id: i64) -> laravel::Result<Option<Value>> {
    #[derive(FromRow)]
    struct Actor {
        id: i64,
        universe_id: i64,
        name: String,
        archetype: String,
        is_alive: bool,
        life_stage: Option<String>,
    }
    let actor = db::query!(
        "SELECT id, universe_id, name, archetype, is_alive, life_stage FROM actors WHERE id = {id}"
    )
    .select_one_as::<Actor>()
    .await;
    let Ok(Some(actor)) = actor else {
        return Ok(None);
    };
    Ok(Some(json!({
        "actor": {
            "id": actor.id,
            "universe_id": actor.universe_id,
            "name": actor.name,
            "archetype": actor.archetype,
            "is_alive": actor.is_alive,
            "life_stage": actor.life_stage,
        },
        "emotions": {},
        "needs": {},
        "goals": [],
        "trait_vector": [],
        "recent_decisions": [],
    })))
}

pub async fn civilization(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "universe_id": row.id,
        "status": row.status,
        "current_tick": row.current_tick,
        "epoch": row.epoch,
        "metrics": {
            "entropy": row.entropy,
            "stability_index": row.structural_coherence,
            "structural_coherence": row.structural_coherence,
            "fitness_score": row.structural_coherence,
        },
        "complexity": {"actor_count": 0, "living_actor_count": 0, "supreme_entity_count": 0},
        "snapshot": Value::Null,
    })))
}

pub async fn world_state(id: i64) -> laravel::Result<Option<Value>> {
    let Some(row) = load(id).await? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "universe_id": row.id,
        "world_id": row.world_id,
        "epoch": Value::Null,
        "religions": [],
        "treaties": [],
        "technologies": [],
    })))
}

pub async fn supreme_entities(id: i64) -> Value {
    json!({"data": [], "universe_id": id})
}

pub async fn causal_links(id: i64) -> Value {
    json!({"data": {"universe_id": id, "links": []}})
}

fn pulse_body(row: &UniverseRow) -> Value {
    json!({
        "universe_id": row.id,
        "tick": row.current_tick,
        "era": row.epoch.to_string(),
        "pulse": {
            "entropy": row.entropy,
            "stability_index": row.structural_coherence,
            "entropy_threshold": 0.8,
            "collapse_probability": (row.entropy / 1.5).clamp(0.0, 1.0),
        },
        "layers": {"physical": {}, "life": {}, "social": {}, "narrative": {}},
        "materials": [],
        "civilization": {},
        "vfx_config": {},
    })
}

fn side(row: &UniverseRow) -> Value {
    json!({"id": row.id, "name": row.name, "tick": row.current_tick, "entropy": row.entropy, "stability": row.structural_coherence})
}

async fn load(id: i64) -> laravel::Result<Option<UniverseRow>> {
    db::query!(
        "SELECT id, world_id, name, status, current_tick, epoch, entropy, structural_coherence
         FROM universes WHERE id = {id}"
    )
    .select_one_as::<UniverseRow>()
    .await
}
