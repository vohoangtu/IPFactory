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
    parse_json, snapshot_json, universe_detail, universe_summary, world_json, SnapshotFields,
    UniverseFields, WorldFields,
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
