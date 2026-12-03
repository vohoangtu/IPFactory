//! Đọc bảng PHP đang có bằng `db::query!`.
//!
//! Không bind `laravel::time::Timestamp`. Cột `timestamps()` của Laravel PHP là
//! `timestamp without time zone`, còn Timestamp của Laravel Rust bind `timestamptz`
//! (laravel/rust-framework#557). Cột thời gian được lấy bằng `::text`.
//!
//! Không ghi bảng `migrations`. Laravel Rust dùng cùng tên bảng (`migration`, `batch`)
//! với PHP; chạy `migrate` sẽ trộn lịch sử. Process này không đăng ký migration.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

use crate::sim::shape::{
    chronicle_type, dominant_trait, normalize_status, parse_json, snapshot_json, universe_detail,
    universe_summary, world_json, SnapshotFields, UniverseFields, WorldFields,
};

#[derive(FromRow)]
struct UniverseRow {
    id: i64,
    world_id: i64,
    name: Option<String>,
    status: Option<String>,
    current_tick: i64,
    epoch: i32,
    structural_coherence: f64,
    entropy: f64,
    state_vector: Option<String>,
    axioms: Option<String>,
    world_name: Option<String>,
    world_slug: Option<String>,
    world_origin: Option<String>,
    world_axiom: Option<String>,
    world_current_genre: Option<String>,
    world_base_genre: Option<String>,
    world_is_autonomic: Option<bool>,
    branch_count: i64,
    anomaly_count: i64,
    snap_id: Option<i64>,
    snap_tick: Option<i64>,
    snap_schema_version: Option<i32>,
    snap_created_at: Option<String>,
    snap_entropy: Option<f64>,
    snap_stability: Option<f64>,
    snap_metrics: Option<String>,
}

fn json_or_empty(text: Option<&str>) -> Value {
    let parsed = parse_json(text);
    if parsed.is_null() { json!({}) } else { parsed }
}

fn shape_row(row: &UniverseRow, include_detail: bool) -> Value {
    let metrics = json_or_empty(row.snap_metrics.as_deref());
    let axiom = json_or_empty(row.world_axiom.as_deref());
    let world = row.world_name.as_ref().map(|name| {
        world_json(&WorldFields {
            id: row.world_id,
            name,
            slug: row.world_slug.as_deref().unwrap_or(""),
            origin: row.world_origin.as_deref().unwrap_or("generic"),
            axiom: &axiom,
            current_genre: row.world_current_genre.as_deref(),
            base_genre: row.world_base_genre.as_deref(),
            is_autonomic: row.world_is_autonomic.unwrap_or(false),
        })
    });
    let snapshot = match (row.snap_id, row.snap_tick) {
        (Some(id), Some(tick)) => Some(snapshot_json(&SnapshotFields {
            id,
            universe_id: row.id,
            tick,
            schema_version: row.snap_schema_version.unwrap_or(1),
            created_at: row.snap_created_at.as_deref(),
            entropy: row.snap_entropy.unwrap_or(0.0),
            stability_index: row.snap_stability.unwrap_or(0.0),
            metrics: &metrics,
        })),
        _ => None,
    };
    let summary = universe_summary(&UniverseFields {
        id: row.id,
        world_id: row.world_id,
        name: row.name.as_deref(),
        status: row.status.as_deref(),
        current_tick: row.current_tick,
        epoch: i64::from(row.epoch),
        structural_coherence: row.structural_coherence,
        entropy: row.entropy,
        informational_mass: metrics
            .get("informational_mass")
            .or_else(|| metrics.get("mass"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        branch_count: row.branch_count,
        anomaly_count: row.anomaly_count,
        world_name: row.world_name.as_deref(),
        world,
        latest_snapshot: snapshot,
    });
    if include_detail {
        universe_detail(
            summary,
            &json_or_empty(row.state_vector.as_deref()),
            &json_or_empty(row.axioms.as_deref()),
        )
    } else {
        summary
    }
}

pub async fn list_universes(world_id: Option<i64>) -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT u.id, u.world_id, u.name, u.status, u.current_tick, u.epoch,
                u.structural_coherence::float8 AS structural_coherence,
                u.entropy::float8 AS entropy,
           u.state_vector::text AS state_vector,
           u.axioms::text AS axioms,
           w.name AS world_name, w.slug AS world_slug, w.origin AS world_origin,
           w.axiom::text AS world_axiom,
                w.current_genre AS world_current_genre, w.base_genre AS world_base_genre,
                w.is_autonomic AS world_is_autonomic,
                (SELECT COUNT(*) FROM universes c WHERE c.parent_universe_id = u.id) AS branch_count,
                (SELECT COUNT(*) FROM myth_scars m WHERE m.universe_id = u.id AND m.resolved_at_tick IS NULL) AS anomaly_count,
                (SELECT s.id FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_id,
                (SELECT s.tick FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_tick,
                (SELECT s.schema_version FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_schema_version,
                (SELECT s.created_at::text FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_created_at,
                (SELECT s.entropy::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_entropy,
                (SELECT s.stability_index::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_stability,
                (SELECT s.metrics::text FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_metrics
         FROM universes u
         LEFT JOIN worlds w ON w.id = u.world_id
         WHERE ({world_id}::bigint IS NULL OR u.world_id = {world_id})
         ORDER BY u.id"
    )
    .select_as::<UniverseRow>()
    .await?;
    Ok(rows.iter().map(|row| shape_row(row, false)).collect())
}

pub async fn find_universe(id: i64) -> laravel::Result<Option<Value>> {
    let row = db::query!(
        "SELECT u.id, u.world_id, u.name, u.status, u.current_tick, u.epoch,
                u.structural_coherence::float8 AS structural_coherence,
                u.entropy::float8 AS entropy,
           u.state_vector::text AS state_vector,
           u.axioms::text AS axioms,
           w.name AS world_name, w.slug AS world_slug, w.origin AS world_origin,
           w.axiom::text AS world_axiom,
                w.current_genre AS world_current_genre, w.base_genre AS world_base_genre,
                w.is_autonomic AS world_is_autonomic,
                (SELECT COUNT(*) FROM universes c WHERE c.parent_universe_id = u.id) AS branch_count,
                (SELECT COUNT(*) FROM myth_scars m WHERE m.universe_id = u.id AND m.resolved_at_tick IS NULL) AS anomaly_count,
                (SELECT s.id FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_id,
                (SELECT s.tick FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_tick,
                (SELECT s.schema_version FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_schema_version,
                (SELECT s.created_at::text FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_created_at,
                (SELECT s.entropy::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_entropy,
                (SELECT s.stability_index::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_stability,
                (SELECT s.metrics::text FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_metrics
         FROM universes u
         LEFT JOIN worlds w ON w.id = u.world_id
         WHERE u.id = {id}"
    )
    .select_one_as::<UniverseRow>()
    .await?;
    Ok(row.as_ref().map(|row| shape_row(row, true)))
}

#[derive(FromRow)]
struct SnapshotRow {
    id: i64,
    universe_id: i64,
    tick: i64,
    schema_version: Option<i32>,
    created_at: Option<String>,
    entropy: Option<f64>,
    stability_index: Option<f64>,
    metrics: Option<String>,
}

pub async fn list_snapshots(universe_id: i64, limit: i64) -> laravel::Result<Vec<Value>> {
    let rows = db::query!(
        "SELECT id, universe_id, tick, schema_version, created_at::text AS created_at,
                entropy::float8 AS entropy, stability_index::float8 AS stability_index,
                metrics::text AS metrics
         FROM universe_snapshots
         WHERE universe_id = {universe_id}
         ORDER BY tick DESC
         LIMIT {limit}"
    )
    .select_as::<SnapshotRow>()
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            let metrics = json_or_empty(row.metrics.as_deref());
            snapshot_json(&SnapshotFields {
                id: row.id,
                universe_id: row.universe_id,
                tick: row.tick,
                schema_version: row.schema_version.unwrap_or(1),
                created_at: row.created_at.as_deref(),
                entropy: row.entropy.unwrap_or(0.0),
                stability_index: row.stability_index.unwrap_or(0.0),
                metrics: &metrics,
            })
        })
        .collect())
}

#[derive(FromRow)]
struct AdvanceSource {
    status: Option<String>,
    current_tick: i64,
    state_vector: Option<String>,
    kernel_genome: Option<String>,
    world_id: i64,
    origin: Option<String>,
    axiom: Option<String>,
    world_seed: Option<String>,
}

pub struct LoadedAdvance {
    pub status: Option<String>,
    pub current_tick: i64,
    pub state_vector: Value,
    pub kernel_genome: Value,
    pub world_id: i64,
    pub origin: String,
    pub axiom: Value,
    pub world_seed: Value,
}

pub async fn load_for_advance(id: i64) -> laravel::Result<Option<LoadedAdvance>> {
    let row = db::query!(
        "SELECT u.status, u.current_tick, u.state_vector::text AS state_vector,
                u.kernel_genome::text AS kernel_genome, u.world_id, w.origin,
                w.axiom::text AS axiom, w.world_seed::text AS world_seed
         FROM universes u
         LEFT JOIN worlds w ON w.id = u.world_id
         WHERE u.id = {id}"
    )
    .select_one_as::<AdvanceSource>()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    Ok(Some(LoadedAdvance {
        status: row.status,
        current_tick: row.current_tick,
        state_vector: json_or_empty(row.state_vector.as_deref()),
        kernel_genome: parse_json(row.kernel_genome.as_deref()),
        world_id: row.world_id,
        origin: row.origin.unwrap_or_else(|| "generic".into()),
        axiom: json_or_empty(row.axiom.as_deref()),
        world_seed: parse_json(row.world_seed.as_deref()),
    }))
}

pub async fn persist_advance(
    universe_id: i64,
    tick: i64,
    state_vector: &Value,
    entropy: f64,
    stability_index: f64,
    metrics: &Value,
    sci: f64,
) -> laravel::Result<()> {
    let state_vector = serde_json::to_string(state_vector).unwrap_or_else(|_| "{}".into());
    let metrics = serde_json::to_string(metrics).unwrap_or_else(|_| "{}".into());
    db::query!(
        "UPDATE universes
         SET current_tick = {tick}, entropy = {entropy}, structural_coherence = {sci},
             state_vector = {state_vector}::json, updated_at = CURRENT_TIMESTAMP
         WHERE id = {universe_id}"
    )
    .update()
    .await?;
    db::query!(
        "INSERT INTO universe_snapshots
            (universe_id, tick, schema_version, state_vector, entropy, stability_index, metrics, created_at, updated_at)
         VALUES
            ({universe_id}, {tick}, 3, {state_vector}::json, {entropy}, {stability_index}, {metrics}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         ON CONFLICT (universe_id, tick) DO UPDATE SET
            state_vector = EXCLUDED.state_vector,
            entropy = EXCLUDED.entropy,
            stability_index = EXCLUDED.stability_index,
            metrics = EXCLUDED.metrics,
            schema_version = EXCLUDED.schema_version,
            updated_at = CURRENT_TIMESTAMP"
    )
    .insert()
    .await?;
    Ok(())
}

#[derive(FromRow)]
struct WorldRow {
    id: i64,
    name: String,
    slug: String,
    origin: Option<String>,
    axiom: Option<String>,
    current_genre: Option<String>,
    base_genre: Option<String>,
    is_autonomic: Option<bool>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[derive(FromRow)]
struct WorldUniverseRow {
    id: i64,
    world_id: i64,
    name: Option<String>,
    status: Option<String>,
    current_tick: i64,
}

pub async fn list_worlds() -> laravel::Result<Vec<Value>> {
    let worlds = db::query!(
        "SELECT id, name, slug, origin, axiom::text AS axiom, current_genre, base_genre,
                is_autonomic, created_at::text AS created_at, updated_at::text AS updated_at
         FROM worlds ORDER BY id"
    )
    .select_as::<WorldRow>()
    .await?;
    let universes = db::query!(
        "SELECT id, world_id, name, status, current_tick FROM universes ORDER BY id"
    )
    .select_as::<WorldUniverseRow>()
    .await?;

    Ok(worlds
        .into_iter()
        .map(|world| {
            let axiom = json_or_empty(world.axiom.as_deref());
            let mut body = world_json(&WorldFields {
                id: world.id,
                name: &world.name,
                slug: &world.slug,
                origin: world.origin.as_deref().unwrap_or("generic"),
                axiom: &axiom,
                current_genre: world.current_genre.as_deref(),
                base_genre: world.base_genre.as_deref(),
                is_autonomic: world.is_autonomic.unwrap_or(false),
            });
            let nested: Vec<Value> = universes
                .iter()
                .filter(|row| row.world_id == world.id)
                .map(|row| {
                    json!({
                        "id": row.id,
                        "world_id": row.world_id,
                        "name": row.name,
                        "status": row.status,
                        "current_tick": row.current_tick,
                    })
                })
                .collect();
            if let Some(obj) = body.as_object_mut() {
                obj.insert("created_at".into(), json!(world.created_at));
                obj.insert("updated_at".into(), json!(world.updated_at));
                obj.insert("universes".into(), Value::Array(nested));
            }
            body
        })
        .collect())
}

pub async fn metrics(universe_id: i64) -> laravel::Result<Option<Value>> {
    #[derive(FromRow)]
    struct Row {
        id: i64,
        status: Option<String>,
        current_tick: i64,
        structural_coherence: f64,
        entropy: f64,
        snapshot_count: i64,
        branch_count: i64,
        actor_count: i64,
        chronicle_count: i64,
        anomaly_count: i64,
        myth_count: i64,
        religion_count: i64,
        snap_entropy: Option<f64>,
        snap_stability: Option<f64>,
        snap_metrics: Option<String>,
    }
    let row = db::query!(
        "SELECT u.id, u.status, u.current_tick,
                u.structural_coherence::float8 AS structural_coherence,
                u.entropy::float8 AS entropy,
                (SELECT COUNT(*) FROM universe_snapshots s WHERE s.universe_id = u.id) AS snapshot_count,
                (SELECT COUNT(*) FROM universes c WHERE c.parent_universe_id = u.id) AS branch_count,
                (SELECT COUNT(*) FROM actors a WHERE a.universe_id = u.id) AS actor_count,
                (SELECT COUNT(*) FROM chronicles ch WHERE ch.universe_id = u.id) AS chronicle_count,
                (SELECT COUNT(*) FROM myth_scars m WHERE m.universe_id = u.id AND m.resolved_at_tick IS NULL) AS anomaly_count,
                (SELECT COUNT(*) FROM myths my WHERE my.universe_id = u.id) AS myth_count,
                (SELECT COUNT(*) FROM religions r WHERE r.universe_id = u.id) AS religion_count,
                (SELECT s.entropy::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_entropy,
                (SELECT s.stability_index::float8 FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_stability,
                (SELECT s.metrics::text FROM universe_snapshots s WHERE s.universe_id = u.id ORDER BY s.tick DESC LIMIT 1) AS snap_metrics
         FROM universes u WHERE u.id = {universe_id}"
    )
    .select_one_as::<Row>()
    .await?;
    let Some(row) = row else { return Ok(None) };
    let metrics = json_or_empty(row.snap_metrics.as_deref());
    let stability = if row.structural_coherence > 0.0 {
        (row.structural_coherence * 100.0 * 100.0).round() / 100.0
    } else {
        (row.snap_stability.unwrap_or(0.0) * 100.0 * 100.0).round() / 100.0
    };
    let entropy = if row.entropy != 0.0 { row.entropy } else { row.snap_entropy.unwrap_or(0.0) };
    Ok(Some(json!({
        "universe_id": row.id,
        "status": normalize_status(row.status.as_deref()),
        "current_tick": row.current_tick,
        "stability": stability,
        "entropy": entropy,
        "snapshot_count": row.snapshot_count,
        "branch_count": row.branch_count,
        "actor_count": row.actor_count,
        "chronicle_count": row.chronicle_count,
        "anomaly_count": row.anomaly_count,
        "myth_count": row.myth_count,
        "religion_count": row.religion_count,
        "material_identity": metrics.get("material_identity").cloned().unwrap_or(json!({})),
        "culture_identity": metrics.get("culture_identity").cloned().unwrap_or(json!({})),
    })))
}

pub async fn list_actors(universe_id: i64) -> laravel::Result<Vec<Value>> {
    #[derive(FromRow)]
    struct Row {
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
        last_decision: Option<String>,
    }
    let rows = db::query!(
        "SELECT a.id, a.universe_id, a.name, a.archetype, a.traits::text AS traits, a.is_alive,
                a.life_stage, a.birth_tick, a.death_tick, a.metrics::text AS metrics,
                (SELECT d.reasoning FROM agent_decisions d WHERE d.actor_id = a.id ORDER BY d.tick DESC LIMIT 1) AS last_decision
         FROM actors a WHERE a.universe_id = {universe_id} ORDER BY a.id"
    )
    .select_as::<Row>()
    .await?;
    Ok(rows.iter().map(|row| {
        let traits = parse_json(row.traits.as_deref());
        let metrics = json_or_empty(row.metrics.as_deref());
        let influence = metrics.get("influence").and_then(Value::as_f64).unwrap_or(0.0);
        json!({
            "id": row.id,
            "universe_id": row.universe_id,
            "name": row.name,
            "role": if row.archetype.is_empty() { "Unknown role" } else { row.archetype.as_str() },
            "archetype": row.archetype,
            "influence": influence,
            "alignment": dominant_trait(&traits).unwrap_or_else(|| if row.is_alive { "Adaptive".into() } else { "Dormant".into() }),
            "last_decision": row.last_decision.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "No recent decision recorded.".into()),
            "is_alive": row.is_alive,
            "life_stage": row.life_stage,
            "birth_tick": row.birth_tick.unwrap_or(0),
            "death_tick": row.death_tick,
        })
    }).collect())
}

pub async fn list_chronicles(universe_id: i64) -> laravel::Result<Vec<Value>> {
    let rows = chronicle_rows(Some(universe_id), None).await?;
    Ok(rows.into_iter().map(|row| chronicle_json(&row, false)).collect())
}

pub async fn find_chronicle(id: i64) -> laravel::Result<Option<Value>> {
    let rows = chronicle_rows(None, Some(id)).await?;
    Ok(rows.into_iter().next().map(|row| chronicle_json(&row, true)))
}

#[derive(FromRow)]
struct ChronicleRow {
    id: i64,
    universe_id: i64,
    from_tick: i64,
    to_tick: Option<i64>,
    kind: String,
    content: String,
    importance: Option<f64>,
    actor_id: Option<i64>,
    world_event_id: Option<String>,
    raw_payload: Option<String>,
}

async fn chronicle_rows(universe_id: Option<i64>, id: Option<i64>) -> laravel::Result<Vec<ChronicleRow>> {
    db::query!(
        "SELECT id, universe_id, from_tick, to_tick, type AS kind, content, importance, actor_id,
                world_event_id::text AS world_event_id, raw_payload::text AS raw_payload
         FROM chronicles
         WHERE ({universe_id}::bigint IS NULL OR universe_id = {universe_id})
           AND ({id}::bigint IS NULL OR id = {id})
         ORDER BY from_tick DESC, id DESC"
    )
    .select_as()
    .await
}

fn chronicle_json(row: &ChronicleRow, include_script: bool) -> Value {
    let payload = parse_json(row.raw_payload.as_deref());
    let title = payload.get("title").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| {
        let kind = chronicle_type(Some(row.kind.as_str()));
        format!("{kind} Chronicle")
    });
    let script = payload.get("animation_script").cloned();
    json!({
        "id": row.id,
        "universe_id": row.universe_id,
        "tick": row.to_tick.unwrap_or(row.from_tick),
        "from_tick": row.from_tick,
        "to_tick": row.to_tick.unwrap_or(row.from_tick),
        "title": title,
        "summary": if row.content.is_empty() { "No summary available." } else { row.content.as_str() },
        "content": row.content,
        "type": chronicle_type(Some(row.kind.as_str())),
        "importance": row.importance.unwrap_or(0.0),
        "actor_id": row.actor_id,
        "world_event_id": row.world_event_id,
        "has_animation": script.is_some() && !script.as_ref().unwrap().is_null(),
        "animation_script": if include_script { script } else { None },
    })
}

#[derive(FromRow)]
struct IdOnly {
    id: i64,
}

pub async fn create_genesis(name: &str, base_genre: Option<&str>, axioms: &Value) -> laravel::Result<i64> {
    let genre = base_genre.unwrap_or("fantasy");
    let slug = format!("{}-{}", slug_base(name), &crate::auth::random_plain(6).to_lowercase());
    let axiom = serde_json::to_string(axioms).unwrap_or_else(|_| "{}".into());
    let state = r#"{"entropy":0.0,"stability_index":1.0,"metrics":{}}"#;
    let universe_name = format!("Genesis of {name}");
    let seed = (crate::auth::random_plain(8).bytes().fold(1u32, |acc, byte| acc.wrapping_mul(33).wrapping_add(u32::from(byte))) % 2_000_000_000) as i64;
    let world = db::query!(
        "INSERT INTO worlds (name, slug, base_genre, current_genre, axiom, origin, is_autonomic, global_tick, created_at, updated_at)
         VALUES ({name}, {slug}, {genre}, {genre}, {axiom}::json, 'observer_genesis', TRUE, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id"
    )
    .select_one_as::<IdOnly>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    let world_id = world.id;
    let universe = db::query!(
        "INSERT INTO universes (world_id, name, status, current_tick, epoch, entropy, structural_coherence, state_vector, seed, created_at, updated_at)
         VALUES ({world_id}, {universe_name}, 'active', 0, 1, 0, 1, {state}::json, {seed}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         RETURNING id"
    )
    .select_one_as::<IdOnly>()
    .await?
    .ok_or_else(|| laravel::abort(500))?;
    Ok(universe.id)
}

pub async fn toggle_status(id: i64) -> laravel::Result<Option<String>> {
    #[derive(FromRow)]
    struct StatusRow { status: Option<String> }
    let row = db::query!("SELECT status FROM universes WHERE id = {id}")
        .select_one_as::<StatusRow>()
        .await?;
    let Some(row) = row else { return Ok(None) };
    let next = if row.status.as_deref() == Some("active") { "inactive" } else { "active" };
    db::query!("UPDATE universes SET status = {next}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;
    Ok(Some(next.to_string()))
}

pub async fn delete_universe(id: i64) -> laravel::Result<bool> {
    db::query!("DELETE FROM universe_snapshots WHERE universe_id = {id}").update().await?;
    let deleted = db::query!("DELETE FROM universes WHERE id = {id}").update().await?;
    Ok(deleted > 0)
}

fn slug_base(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}
