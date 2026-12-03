use laravel::testing::prelude::*;
use serde_json::Value;

fn enabled() -> bool {
    std::env::var("ORCHESTRATOR_DATABASE_URL")
        .ok()
        .is_some_and(|url| !url.is_empty())
}

#[laravel::test]
async fn snapshots_and_subscribe_proxy_use_the_existing_tables(app: laravel::Application) {
    if !enabled() {
        return;
    }
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS universes (
            id bigserial PRIMARY KEY,
            world_id bigint NOT NULL DEFAULT 1,
            status varchar(32) NOT NULL DEFAULT 'active',
            current_tick bigint NOT NULL DEFAULT 0,
            epoch integer NOT NULL DEFAULT 1,
            structural_coherence double precision NOT NULL DEFAULT 0,
            entropy double precision NOT NULL DEFAULT 0,
            name varchar(255) NULL,
            state_vector json NULL,
            axioms json NULL
        )"
    )
    .insert()
    .await
    .expect("universes");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS universe_snapshots (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            tick bigint NOT NULL,
            schema_version smallint NOT NULL DEFAULT 1,
            state_vector json NOT NULL DEFAULT '{{}}',
            entropy numeric(10,6) NULL,
            stability_index numeric(10,6) NULL,
            metrics json NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL,
            UNIQUE (universe_id, tick)
        )"
    )
    .insert()
    .await
    .expect("snapshots");
    laravel::db::query!("DELETE FROM universe_snapshots").update().await.expect("clear snaps");
    laravel::db::query!("DELETE FROM universes").update().await.expect("clear universes");
    laravel::db::query!(
        "INSERT INTO universes (id, world_id, status, name, current_tick)
         VALUES (7, 1, 'active', 'Ada', 3)"
    )
    .insert()
    .await
    .expect("universe");
    let state = r#"{"tick":3}"#;
    let metrics = r#"{"informational_mass":1.5}"#;
    laravel::db::query!(
        "INSERT INTO universe_snapshots (universe_id, tick, schema_version, state_vector, entropy, stability_index, metrics, created_at, updated_at)
         VALUES (7, 3, 3, {state}::json, 0.2, 0.5, {metrics}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("snapshot");

    let listed = app.get("/api/worldos/universes/7/snapshots?limit=10").await;
    listed.assert_ok();
    let body: Value = listed.json();
    let rows = body["data"].as_array().expect("snapshot collection");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["tick"], 3);
    assert_eq!(rows[0]["schema_version"], 3);
    assert_eq!(rows[0]["label"], "Snapshot 3");

    let allowed = app
        .post("/api/worldos/centrifugo/subscribe")
        .json(serde_json::json!({
            "client": "abc",
            "transport": "websocket",
            "protocol": "json",
            "encoding": "json",
            "user": "",
            "channel": "universes:7:narrative"
        }))
        .await;
    allowed.assert_ok();
    let allowed_body: Value = allowed.json();
    assert!(allowed_body.get("result").is_some());

    let loom = app
        .post("/api/worldos/centrifugo/subscribe")
        .json(serde_json::json!({ "channel": "loom:system:status" }))
        .await;
    loom.assert_ok();
    let loom_body: Value = loom.json();
    assert!(loom_body.get("result").is_some());

    let denied = app
        .post("/api/worldos/centrifugo/subscribe")
        .json(serde_json::json!({ "channel": "universes:7:secret" }))
        .await;
    denied.assert_ok();
    let denied_body: Value = denied.json();
    assert_eq!(denied_body["error"]["code"], 403);
}
