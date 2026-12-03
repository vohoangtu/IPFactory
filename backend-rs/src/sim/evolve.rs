//! Sau advance: kéo trait, tick tổ chức, ma sát ngoại giao và cạnh xã hội.
//!
//! `SimulationRng::nextFloat` của PHP 8 trả 0 vì hằng SplitMix không vừa `PHP_INT_MAX`.
//! Rust dùng SplitMix 64-bit bọc số (`SparkRng`) để nhiễu nằm trong [-0.01, 0.01]. Đây là sửa bug.
//! `CognitiveDynamicsEngine` đọc `aggressionField`, nhưng `SocialField` chỉ có `powerField`.
//! Rust kéo Dominance/Vengeance/Coercion về `powerField`. Đây cũng là sửa bug.
//!
//! Các nhánh `mt_rand` dùng Mt19937 của PHP 8, seed = mix(universe seed, tick, actor hoặc salt).

use laravel::db::{self, FromRow};
use serde_json::{json, Map, Value};

use crate::sim::orchestration::SparkRng;
use crate::sim::php_mt::{branch_seed, PhpMt};

#[derive(Clone, Debug)]
pub struct ActorTraits {
    pub id: i64,
    pub traits: Map<String, Value>,
}

pub struct SocialMeans {
    pub power: f64,
    pub knowledge: f64,
    pub meaning: f64,
    pub belonging: f64,
}

pub fn social_means(actors: &[ActorTraits]) -> SocialMeans {
    let n = actors.len() as f64;
    let mut power = 0.0;
    let mut knowledge = 0.0;
    let mut meaning = 0.0;
    let mut belonging = 0.0;
    for actor in actors {
        let t = |key, default| num(actor.traits.get(key), default);
        power += t("Dominance", 0.5) * 0.6 + t("Coercion", 0.5) * 0.4;
        knowledge += t("Curiosity", 0.5);
        meaning += t("Hope", 0.5) * 0.7 + (1.0 - t("Dogmatism", 0.5)) * 0.3;
        belonging += t("Solidarity", 0.5) * 0.4 + t("Conformity", 0.5) * 0.3 + t("Loyalty", 0.3);
    }
    SocialMeans {
        power: power / n,
        knowledge: knowledge / n,
        meaning: meaning / n,
        belonging: belonging / n,
    }
}

pub fn evolve_traits(actor: &ActorTraits, field: &SocialMeans, seed: i64, tick: i64) -> Map<String, Value> {
    let mut rng = SparkRng::new(seed, tick, actor.id);
    let mut next = Map::new();
    for (key, value) in &actor.traits {
        let current = num(Some(value), 0.0);
        let target = field_for(key, field);
        let pull = (target - current) * 0.02;
        let damping = current * current * 0.05;
        let noise = (rng.next_float() * 2.0 - 1.0) * 0.01;
        next.insert(key.clone(), json!((current + pull - damping + noise).clamp(0.0, 1.0)));
    }
    next
}

pub fn tick_institution(org_capacity: f64, memory: f64, ideology: &Value, influence: &Value, zones: &Value) -> (f64, f64, Value) {
    let zones = zones.as_array().cloned().unwrap_or_default();
    let mut map = influence.as_object().cloned().unwrap_or_default();
    let mut total = 0.0;
    for zone in &zones {
        let id = zone.get("id").map(|value| match value {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }).unwrap_or_else(|| "0".into());
        let current = num(map.get(&id), 0.0);
        let align = alignment(ideology, zone.get("culture").unwrap_or(&json!({})));
        let growth = if align > 0.4 { 0.02 * align } else { -0.01 * (1.0 - align) };
        let updated = (current + growth).clamp(0.0, 1.0);
        total += updated;
        map.insert(id, json!(updated));
    }
    let maintenance = (zones.len() as f64 * 0.03) * (1.1 - memory);
    let capacity = (org_capacity + total * 0.15 - maintenance).max(0.0);
    let memory = (memory * 0.999).max(0.1);
    (capacity, memory, Value::Object(map))
}

pub fn friction(left: &Value, right: &Value) -> f64 {
    let left = left.as_object();
    let right = right.as_object();
    let (Some(left), Some(right)) = (left, right) else {
        return 0.5;
    };
    if left.is_empty() || right.is_empty() {
        return 0.5;
    }
    let mut keys: Vec<&String> = left.keys().chain(right.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut dist = 0.0;
    for key in keys {
        let a = num(left.get(key), 0.5);
        let b = num(right.get(key), 0.5);
        dist += (a - b) * (a - b);
    }
    (dist.sqrt() / 1.5).min(1.0)
}

pub fn diplomacy_status(friction: f64) -> &'static str {
    if friction > 0.85 {
        "WAR"
    } else if friction > 0.7 {
        "HOSTILE"
    } else if friction < 0.2 {
        "ALLIANCE"
    } else if friction < 0.4 {
        "FRIENDLY"
    } else {
        "NEUTRAL"
    }
}

pub fn relationship_weight(left: &Map<String, Value>, right: &Map<String, Value>) -> f64 {
    let a = num(left.get("Dominance"), 0.5);
    let b = num(right.get("Dominance"), 0.5);
    1.0 - (a - b).abs()
}

pub async fn apply(universe_id: i64, tick: i64) -> laravel::Result<()> {
    ensure_tables().await?;
    #[derive(FromRow)]
    struct SeedRow {
        seed: i64,
    }
    let seed = db::query!("SELECT seed FROM universes WHERE id = {universe_id}")
        .select_one_as::<SeedRow>()
        .await?
        .map(|row| row.seed)
        .unwrap_or(0);
    #[derive(FromRow)]
    struct ActorRow {
        id: i64,
        traits: Option<String>,
        metrics: Option<String>,
    }
    let rows = db::query!(
        "SELECT id, traits::text AS traits, metrics::text AS metrics FROM actors WHERE universe_id = {universe_id} AND is_alive IS TRUE ORDER BY id"
    )
    .select_as::<ActorRow>()
    .await
    .unwrap_or_default();
    if !rows.is_empty() {
        let actors: Vec<ActorTraits> = rows
            .iter()
            .map(|row| ActorTraits {
                id: row.id,
                traits: object(&row.traits),
            })
            .collect();
        let field = social_means(&actors);
        let evolved: Vec<(i64, Map<String, Value>, Value, bool)> = actors
            .iter()
            .zip(rows.iter())
            .map(|(actor, row)| {
                let traits = evolve_traits(actor, &field, seed, tick);
                let mut metrics = object_value(&row.metrics);
                let influence = num(metrics.get("influence"), 0.5) + 0.01;
                metrics.insert("influence".into(), json!(influence));
                if influence > 2.0 {
                    metrics.insert("social_class".into(), json!("elite"));
                } else if influence < 0.1 {
                    metrics.insert("social_class".into(), json!("outcast"));
                }
                let life = PhpMt::seed(branch_seed(seed, tick, actor.id)).mt_rand(1, 100);
                let noted = life > 90;
                if noted {
                    metrics.insert("life_event".into(), json!(crate::sim::life::fallback(tick)));
                }
                note_radical(&traits, &mut metrics);
                (actor.id, traits, Value::Object(metrics), noted)
            })
            .collect();
        for (id, traits, metrics, noted) in &evolved {
            let traits = Value::Object(traits.clone()).to_string();
            let metrics = metrics.to_string();
            db::query!("UPDATE actors SET traits = {traits}::json, metrics = {metrics}::json, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
                .update()
                .await?;
            if *noted {
                let _ = crate::sim::life::enqueue(universe_id, *id, tick).await;
            }
        }
        for index in 0..evolved.len() {
            for other in (index + 1)..evolved.len() {
                let weight = relationship_weight(&evolved[index].1, &evolved[other].1);
                let source = evolved[index].0;
                let target = evolved[other].0;
                db::query!(
                    "INSERT INTO actor_relationships (universe_id, source_actor_id, target_actor_id, weight, updated_tick, created_at, updated_at)
                     VALUES ({universe_id}, {source}, {target}, {weight}, {tick}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
                )
                .insert()
                .await?;
                let payload = json!({"source": source, "target": target, "weight": weight, "tick": tick}).to_string();
                db::query!(
                    "INSERT INTO graph_outbox (universe_id, kind, payload, created_at) VALUES ({universe_id}, 'relationship', {payload}::json, CURRENT_TIMESTAMP)"
                )
                .insert()
                .await?;
            }
        }
    }
    let _ = fill_population(universe_id, seed, tick).await;
    tick_stored_institutions(universe_id, tick).await?;
    let _ = spawn_factions(universe_id, seed, tick).await;
    let _ = drain_graph_outbox().await;
    Ok(())
}

const TRAIT_DIMS: [&str; 18] = [
    "Dominance", "Ambition", "Coercion", "Loyalty", "Empathy", "Solidarity", "Conformity", "Pragmatism",
    "Curiosity", "Dogmatism", "RiskTolerance", "Fear", "Vengeance", "Hope", "Grief", "Pride", "Shame", "Longevity",
];

async fn fill_population(universe_id: i64, seed: i64, tick: i64) -> laravel::Result<()> {
    #[derive(FromRow)]
    struct Count { n: i64 }
    let n = db::query!("SELECT COUNT(*)::bigint AS n FROM actors WHERE universe_id = {universe_id} AND is_alive IS TRUE")
        .select_one_as::<Count>()
        .await
        .ok()
        .flatten()
        .map(|row| row.n)
        .unwrap_or(0);
    if n >= 5 {
        return Ok(());
    }
    let mut rng = PhpMt::seed(branch_seed(seed, tick, -1));
    for _ in n..5 {
        let name = format!("Nhân Vật {}", rng.mt_rand(100, 999));
        let mut traits = Map::new();
        for dim in TRAIT_DIMS {
            traits.insert((*dim).to_string(), json!(rng.mt_rand(0, 100) as f64 / 100.0));
        }
        let class = if rng.mt_rand(1, 100) > 80 { "citizen" } else { "serf" };
        let traits = Value::Object(traits).to_string();
        let metrics = json!({"influence": 0.5, "social_class": class}).to_string();
        let archetype = "Người Thường";
        let _ = db::query!(
            "INSERT INTO actors (universe_id, name, archetype, traits, metrics, is_alive, created_at, updated_at)
             VALUES ({universe_id}, {name}, {archetype}, {traits}::json, {metrics}::json, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await;
    }
    Ok(())
}

async fn spawn_factions(universe_id: i64, seed: i64, tick: i64) -> laravel::Result<()> {
    let mut rng = PhpMt::seed(branch_seed(seed, tick, -2));
    let skipped = rng.mt_rand(0, 10) > 3;
    #[derive(FromRow)]
    struct StateRow { state_vector: Option<String>, structural_coherence: f64 }
    let row = db::query!(
        "SELECT state_vector::text AS state_vector, structural_coherence FROM universes WHERE id = {universe_id}"
    )
    .select_one_as::<StateRow>()
    .await
    .ok()
    .flatten();
    let Some(row) = row else { return Ok(()) };
    let zones = row.state_vector.as_deref()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.get("zones").cloned())
        .unwrap_or_else(|| json!([]));
    if !skipped {
        if let Some(zones) = zones.as_array() {
            for zone in zones {
                let stress = zone.get("state").and_then(|s| s.get("material_stress")).or_else(|| zone.get("material_stress"));
                let myth = zone.get("culture").and_then(|c| c.get("myth")).and_then(Value::as_f64).unwrap_or(0.0);
                if num(stress, 0.0) > 0.8 && rng.mt_rand(0, 5) == 0 {
                    let _ = insert_faction(universe_id, tick, "rebel", "Phe nổi dậy").await;
                    break;
                }
                if myth > 0.85 && rng.mt_rand(0, 5) == 0 {
                    let _ = insert_faction(universe_id, tick, "cult", "Giáo phái").await;
                    break;
                }
            }
        }
    }
    if row.structural_coherence < 0.4 {
        #[derive(FromRow)]
        struct Count { n: i64 }
        let actors = db::query!("SELECT COUNT(*)::bigint AS n FROM actors WHERE universe_id = {universe_id} AND is_alive IS TRUE")
            .select_one_as::<Count>().await.ok().flatten().map(|c| c.n).unwrap_or(0);
        if actors < 15 {
            #[derive(FromRow)]
            struct Inst { name: String, org_capacity: f64 }
            let rows = db::query!(
                "SELECT name, org_capacity FROM institutional_entities WHERE universe_id = {universe_id} AND collapsed_at_tick IS NULL"
            )
            .select_as::<Inst>().await.unwrap_or_default();
            for inst in rows {
                if inst.org_capacity > 60.0 && rng.mt_rand(0, 5) == 0 {
                    let name = format!("Lãnh đạo của {}", inst.name);
                    let traits = json!({"Dominance": 0.7}).to_string();
                    let metrics = json!({"influence": inst.org_capacity / 15.0, "social_class": "citizen"}).to_string();
                    let archetype = "Leader";
                    let _ = db::query!(
                        "INSERT INTO actors (universe_id, name, archetype, traits, metrics, is_alive, created_at, updated_at)
                         VALUES ({universe_id}, {name}, {archetype}, {traits}::json, {metrics}::json, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
                    ).insert().await;
                }
            }
        }
    }
    Ok(())
}

async fn insert_faction(universe_id: i64, tick: i64, kind: &str, name: &str) -> laravel::Result<()> {
    let ideology = "{}";
    let influence = "{}";
    db::query!(
        "INSERT INTO institutional_entities
            (universe_id, name, entity_type, ideology_vector, org_capacity, institutional_memory, influence_map, spawned_at_tick, created_at, updated_at)
         VALUES ({universe_id}, {name}, {kind}, {ideology}::json, 15, 0.5, {influence}::json, {tick}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}

async fn tick_stored_institutions(universe_id: i64, tick: i64) -> laravel::Result<()> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        org_capacity: f64,
        institutional_memory: f64,
        ideology_vector: Option<String>,
        influence_map: Option<String>,
        entity_type: String,
    }
    let rows = db::query!(
        "SELECT id, org_capacity, institutional_memory, ideology_vector::text AS ideology_vector,
                influence_map::text AS influence_map, entity_type
         FROM institutional_entities WHERE universe_id = {universe_id} AND collapsed_at_tick IS NULL ORDER BY id"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    #[derive(FromRow)]
    struct StateRow {
        state_vector: Option<String>,
    }
    let zones = db::query!("SELECT state_vector::text AS state_vector FROM universes WHERE id = {universe_id}")
        .select_one_as::<StateRow>()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.state_vector)
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.get("zones").cloned())
        .unwrap_or_else(|| json!([]));
    let mut ideologies = Vec::new();
    for row in &rows {
        let ideology = parse(&row.ideology_vector);
        let influence = parse(&row.influence_map);
        let (capacity, memory, map) = tick_institution(row.org_capacity, row.institutional_memory, &ideology, &influence, &zones);
        let stored = map.to_string();
        let id = row.id;
        db::query!(
            "UPDATE institutional_entities SET org_capacity = {capacity}, institutional_memory = {memory}, influence_map = {stored}::json, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
        )
        .update()
        .await?;
        ideologies.push((row.id, row.entity_type.clone(), ideology));
    }
    let civs: Vec<_> = ideologies.into_iter().filter(|(_, kind, _)| kind == "CIVILIZATION").collect();
    let mut relations = Map::new();
    for i in 0..civs.len() {
        for j in (i + 1)..civs.len() {
            let value = friction(&civs[i].2, &civs[j].2);
            let status = diplomacy_status(value);
            let left = civs[i].0.min(civs[j].0);
            let right = civs[i].0.max(civs[j].0);
            relations.insert(
                format!("rel_{left}_{right}"),
                json!({"status": status, "friction": value, "updated_at_tick": tick, "participants": [left, right]}),
            );
        }
    }
    if !relations.is_empty() {
        store_diplomacy(universe_id, &Value::Object(relations)).await?;
    }
    Ok(())
}

async fn store_diplomacy(universe_id: i64, relations: &Value) -> laravel::Result<()> {
    #[derive(FromRow)]
    struct StateRow {
        state_vector: Option<String>,
    }
    let mut state = db::query!("SELECT state_vector::text AS state_vector FROM universes WHERE id = {universe_id}")
        .select_one_as::<StateRow>()
        .await?
        .and_then(|row| row.state_vector)
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    state.insert("diplomacy".into(), relations.clone());
    let stored = Value::Object(state).to_string();
    db::query!("UPDATE universes SET state_vector = {stored}::json WHERE id = {universe_id}")
        .update()
        .await?;
    Ok(())
}

async fn ensure_tables() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE IF NOT EXISTS actor_relationships (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            source_actor_id bigint NOT NULL,
            target_actor_id bigint NOT NULL,
            weight double precision NOT NULL,
            updated_tick bigint NOT NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    db::query!(
        "CREATE TABLE IF NOT EXISTS graph_outbox (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            kind varchar(64) NOT NULL,
            payload json NOT NULL,
            synced_at timestamp NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    db::query!(
        "CREATE TABLE IF NOT EXISTS rule_mutations (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            dsl_path text NOT NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    let _ = db::query!("ALTER TABLE graph_outbox ADD COLUMN IF NOT EXISTS attempts integer NOT NULL DEFAULT 0").insert().await;
    let _ = db::query!("ALTER TABLE graph_outbox ADD COLUMN IF NOT EXISTS next_attempt_at timestamp NULL").insert().await;
    Ok(())
}

/// Đẩy hàng `graph_outbox` sang Neo4j. Lỗi thì lùi lần thử, scheduler gọi lại khi Neo4j sống.
pub async fn drain_graph_outbox() -> laravel::Result<()> {
    let _ = ensure_tables().await;
    let url = std::env::var("NEO4J_URL").unwrap_or_default();
    if url.is_empty() {
        return Ok(());
    }
    let user = std::env::var("NEO4J_USER").unwrap_or_else(|_| "neo4j".into());
    let password = std::env::var("NEO4J_PASSWORD").unwrap_or_else(|_| "worldos_secret".into());
    #[derive(FromRow)]
    struct Row {
        id: i64,
        payload: String,
        attempts: i32,
    }
    let rows = db::query!(
        "SELECT id, payload::text AS payload, attempts FROM graph_outbox
         WHERE synced_at IS NULL AND (next_attempt_at IS NULL OR next_attempt_at <= CURRENT_TIMESTAMP)
         ORDER BY id LIMIT 20"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    for row in rows {
        let payload: Value = serde_json::from_str(&row.payload).unwrap_or_else(|_| json!({}));
        let source = payload.get("source").cloned().unwrap_or(json!(row.id));
        let target = payload.get("target").cloned().unwrap_or(json!(row.id));
        let weight = payload.get("weight").cloned().unwrap_or(json!(0.0));
        let tick = payload.get("tick").cloned().unwrap_or(json!(0));
        let body = json!({"statements": [{"statement": "MERGE (a:Actor {actor_id: $source}) MERGE (b:Actor {actor_id: $target}) MERGE (a)-[r:RELATES_TO {tick: $tick}]->(b) SET r.weight = $weight", "parameters": {"source": source, "target": target, "tick": tick, "weight": weight}}]}).to_string();
        let sent = laravel::http::client::post(format!("{}/db/neo4j/tx/commit", url.trim_end_matches('/')))
            .header("content-type", "application/json")
            .header("authorization", basic_auth(&user, &password))
            .body(body, "application/json")
            .send()
            .await;
        let id = row.id;
        if sent.as_ref().is_ok_and(|response| response.successful()) {
            let _ = db::query!("UPDATE graph_outbox SET synced_at = CURRENT_TIMESTAMP WHERE id = {id}").update().await;
        } else {
            let wait = (1i64 << row.attempts.min(6)).min(60);
            let _ = db::query!(
                "UPDATE graph_outbox SET attempts = attempts + 1, next_attempt_at = CURRENT_TIMESTAMP + make_interval(secs => {wait}) WHERE id = {id}"
            )
            .update()
            .await;
        }
    }
    Ok(())
}

fn basic_auth(user: &str, password: &str) -> String {
    fn encode(data: &[u8]) -> String {
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        let mut i = 0;
        while i + 3 <= data.len() {
            let n = (u32::from(data[i]) << 16) | (u32::from(data[i + 1]) << 8) | u32::from(data[i + 2]);
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
            out.push(TABLE[(n & 63) as usize] as char);
            i += 3;
        }
        if i < data.len() {
            let mut n = u32::from(data[i]) << 16;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            if i + 1 < data.len() {
                n |= u32::from(data[i + 1]) << 8;
                out.push(TABLE[((n >> 12) & 63) as usize] as char);
                out.push(TABLE[((n >> 6) & 63) as usize] as char);
                out.push('=');
            } else {
                out.push(TABLE[((n >> 12) & 63) as usize] as char);
                out.push('=');
                out.push('=');
            }
        }
        out
    }
    format!("Basic {}", encode(format!("{user}:{password}").as_bytes()))
}

pub async fn mutation_history_size(universe_id: i64) -> i64 {
    let dirs = count_mutation_dirs(std::path::Path::new(
        &std::env::var("WORLDOS_MUTATION_DIR").unwrap_or_else(|_| "storage/app/simulation/mutated_rules".into()),
    ));
    #[derive(FromRow)]
    struct Count {
        n: i64,
    }
    let rows = db::query!("SELECT COUNT(*)::bigint AS n FROM rule_mutations WHERE universe_id = {universe_id}")
        .select_one_as::<Count>()
        .await
        .ok()
        .flatten()
        .map(|row| row.n)
        .unwrap_or(0);
    dirs + rows
}

pub fn count_mutation_dirs(path: &std::path::Path) -> i64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries.filter_map(|entry| entry.ok()).filter(|entry| entry.path().is_dir()).count() as i64
}

fn note_radical(traits: &Map<String, Value>, metrics: &mut Map<String, Value>) {
    let diff = (num(traits.get("Dominance"), 0.0) - num(traits.get("Curiosity"), 0.0)).abs();
    let current = metrics.get("cognitive_state").and_then(Value::as_str).map(str::to_string);
    let mut cycles = num(metrics.get("radical_consecutive_cycles"), 0.0) as i64;
    if current.is_some() {
        if diff < 0.2 {
            cycles += 1;
            if cycles >= 5 {
                metrics.insert("cognitive_state".into(), Value::Null);
                metrics.insert("radical_intensity".into(), json!(0.0));
                cycles = 0;
            }
        } else {
            cycles = 0;
            metrics.insert("radical_intensity".into(), json!(((diff - 0.4) / 0.6).clamp(0.0, 1.0)));
        }
    } else if diff > 0.4 {
        cycles += 1;
        if cycles >= 3 {
            let label = if num(traits.get("Dominance"), 0.0) > num(traits.get("Curiosity"), 0.0) {
                "radical_warrior"
            } else {
                "radical_scholar"
            };
            metrics.insert("cognitive_state".into(), json!(label));
            metrics.insert("radical_intensity".into(), json!(((diff - 0.4) / 0.6).clamp(0.0, 1.0)));
            cycles = 0;
        }
    } else {
        cycles = 0;
    }
    metrics.insert("radical_consecutive_cycles".into(), json!(cycles));
}

fn field_for(trait_name: &str, field: &SocialMeans) -> f64 {
    match trait_name {
        "Dominance" | "Vengeance" | "Coercion" => field.power,
        "Curiosity" | "Pragmatism" | "Ambition" => field.knowledge,
        "Hope" | "Dogmatism" | "Fear" | "Grief" => field.meaning,
        "Conformity" | "Solidarity" | "Loyalty" | "Empathy" | "Pride" | "Shame" => field.belonging,
        _ => 0.5,
    }
}

fn alignment(ideology: &Value, culture: &Value) -> f64 {
    let (Some(ideology), Some(culture)) = (ideology.as_object(), culture.as_object()) else {
        return 0.5;
    };
    if ideology.is_empty() || culture.is_empty() {
        return 0.5;
    }
    let mut diff = 0.0;
    let mut count = 0.0;
    for (key, value) in ideology {
        if let Some(other) = culture.get(key) {
            diff += (num(Some(value), 0.0) - num(Some(other), 0.0)).abs();
            count += 1.0;
        }
    }
    if count == 0.0 { 0.5 } else { 1.0 - diff / count }
}

fn num(value: Option<&Value>, default: f64) -> f64 {
    value.and_then(Value::as_f64).or_else(|| value.and_then(Value::as_i64).map(|item| item as f64)).unwrap_or(default)
}

fn object(raw: &Option<String>) -> Map<String, Value> {
    raw.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok()).and_then(|value| value.as_object().cloned()).unwrap_or_default()
}

fn object_value(raw: &Option<String>) -> Map<String, Value> {
    object(raw)
}

fn parse(raw: &Option<String>) -> Value {
    raw.as_deref().and_then(|text| serde_json::from_str(text).ok()).unwrap_or_else(|| json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn traits_institutions_and_diplomacy_match_the_php_extract() {
        let actors = vec![
            ActorTraits { id: 1, traits: map(json!({"Dominance": 0.2, "Curiosity": 0.4})) },
            ActorTraits { id: 2, traits: map(json!({"Dominance": 0.8, "Curiosity": 0.1})) },
        ];
        let field = social_means(&actors);
        assert!((field.power - 0.5).abs() < 1e-12);
        assert!((field.knowledge - 0.25).abs() < 1e-12);
        let first = evolve_traits(&actors[0], &field, 42, 3);
        let second = evolve_traits(&actors[1], &field, 42, 3);
        assert!((num(first.get("Dominance"), 0.0) - 0.20300048105674394).abs() < 1e-9);
        assert!((num(second.get("Curiosity"), 0.0) - 0.11068725548666083).abs() < 1e-9);
        let (capacity, memory, influence) = tick_institution(15.0, 0.5, &json!({"myth": 0.8}), &json!({"1": 0.2}), &json!([{"id": 1, "culture": {"myth": 0.9}}]));
        assert!((capacity - 15.0147).abs() < 1e-9);
        assert!((memory - 0.4995).abs() < 1e-12);
        assert!((num(influence.get("1"), 0.0) - 0.218).abs() < 1e-12);
        let value = friction(&json!({"myth": 0.9}), &json!({"myth": 0.1}));
        assert!((value - (0.8 / 1.5)).abs() < 1e-12);
        assert_eq!(diplomacy_status(value), "NEUTRAL");
        assert!((relationship_weight(&first, &second) - (1.0 - (num(first.get("Dominance"), 0.0) - num(second.get("Dominance"), 0.0)).abs())).abs() < 1e-12);
    }

    fn map(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }
}
