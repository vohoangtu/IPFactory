use laravel::testing::prelude::*;
use serde_json::Value;

fn enabled() -> bool {
    std::env::var("ORCHESTRATOR_DATABASE_URL")
        .ok()
        .is_some_and(|url| !url.is_empty())
}

#[laravel::test]
async fn create_toggle_metrics_actors_and_chronicles(app: laravel::Application) {
    if !enabled() {
        return;
    }
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS worlds (
            id bigserial PRIMARY KEY,
            name varchar(255) NOT NULL,
            slug varchar(255) NOT NULL UNIQUE,
            base_genre varchar(255) NULL,
            current_genre varchar(255) NULL,
            axiom json NULL,
            origin varchar(255) NULL,
            is_autonomic boolean NOT NULL DEFAULT false,
            global_tick bigint NOT NULL DEFAULT 0,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("worlds");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS base_genre varchar(255) NULL")
        .insert()
        .await
        .expect("base genre");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS current_genre varchar(255) NULL")
        .insert()
        .await
        .expect("current genre");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS axiom json NULL")
        .insert()
        .await
        .expect("axiom");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS origin varchar(255) NULL")
        .insert()
        .await
        .expect("origin");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS is_autonomic boolean NOT NULL DEFAULT false")
        .insert()
        .await
        .expect("autonomic");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS global_tick bigint NOT NULL DEFAULT 0")
        .insert()
        .await
        .expect("global tick");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS created_at timestamp NULL")
        .insert()
        .await
        .expect("world created");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS updated_at timestamp NULL")
        .insert()
        .await
        .expect("world updated");
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS world_seed json NULL")
        .insert()
        .await
        .expect("world seed");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS universes (
            id bigserial PRIMARY KEY,
            world_id bigint NOT NULL,
            name varchar(255) NULL,
            status varchar(32) NOT NULL DEFAULT 'active',
            current_tick bigint NOT NULL DEFAULT 0,
            epoch integer NOT NULL DEFAULT 1,
            entropy double precision NOT NULL DEFAULT 0,
            structural_coherence double precision NOT NULL DEFAULT 0,
            state_vector json NULL,
            axioms json NULL,
            seed bigint NOT NULL DEFAULT 1,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("universes");
    laravel::db::query!("ALTER TABLE universes ADD COLUMN IF NOT EXISTS seed bigint NOT NULL DEFAULT 1")
        .insert()
        .await
        .expect("seed");
    laravel::db::query!("ALTER TABLE universes ADD COLUMN IF NOT EXISTS created_at timestamp NULL")
        .insert()
        .await
        .expect("created");
    laravel::db::query!("ALTER TABLE universes ADD COLUMN IF NOT EXISTS parent_universe_id bigint NULL")
        .insert()
        .await
        .expect("parent");
    laravel::db::query!("ALTER TABLE universes ADD COLUMN IF NOT EXISTS updated_at timestamp NULL")
        .insert()
        .await
        .expect("updated");
    laravel::db::query!("CREATE TABLE IF NOT EXISTS actors (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            name varchar(255) NOT NULL,
            archetype varchar(255) NOT NULL,
            traits json NOT NULL,
            is_alive boolean NOT NULL DEFAULT true,
            life_stage varchar(32) NULL,
            birth_tick bigint NULL,
            death_tick bigint NULL,
            metrics json NULL
        )")
    .insert()
    .await
    .expect("actors");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS agent_decisions (
            id bigserial PRIMARY KEY,
            actor_id bigint NOT NULL,
            tick bigint NOT NULL,
            reasoning text NULL
        )"
    )
    .insert()
    .await
    .expect("decisions");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS chronicles (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            from_tick bigint NOT NULL,
            to_tick bigint NULL,
            type varchar(255) NOT NULL DEFAULT 'chronicle',
            content text NOT NULL,
            importance double precision NULL,
            actor_id bigint NULL,
            world_event_id uuid NULL,
            raw_payload json NULL
        )"
    )
    .insert()
    .await
    .expect("chronicles");
    laravel::db::query!("CREATE TABLE IF NOT EXISTS myth_scars (id bigserial PRIMARY KEY, universe_id bigint NOT NULL, resolved_at_tick bigint NULL)")
        .insert().await.expect("scars");
    laravel::db::query!("CREATE TABLE IF NOT EXISTS myths (id bigserial PRIMARY KEY, universe_id bigint NOT NULL, resolved_at_tick bigint NULL)")
        .insert().await.expect("myths");
    laravel::db::query!("CREATE TABLE IF NOT EXISTS religions (id bigserial PRIMARY KEY, universe_id bigint NOT NULL, resolved_at_tick bigint NULL)")
        .insert().await.expect("religions");

    unsafe { std::env::set_var("ADMIN_EMAILS", "writer-world@example.com") };
    let registered = app
        .post("/api/auth/register")
        .json(serde_json::json!({
            "name": "Writer",
            "email": "writer-world@example.com",
            "password": "correct-horse",
            "password_confirmation": "correct-horse"
        }))
        .await;
    let status = registered.status();
    let body: Value = registered.json();
    let token = if status == 201 {
        body["access_token"].as_str().unwrap().to_string()
    } else {
        let login = app
            .post("/api/auth/login")
            .json(serde_json::json!({"email": "writer-world@example.com", "password": "correct-horse"}))
            .await;
        login.assert_ok();
        let login_body: Value = login.json();
        login_body["access_token"].as_str().unwrap().to_string()
    };

    let created = app
        .post("/api/worldos/universes")
        .header("authorization", format!("Bearer {token}"))
        .json(serde_json::json!({"name": "Harbor", "base_genre": "maritime"}))
        .await;
    created.assert_status(201);
    let created_body: Value = created.json();
    let universe_id = created_body["data"]["id"].as_i64().expect("id");
    assert_eq!(created_body["data"]["name"], "Genesis of Harbor");
    assert_eq!(created_body["data"]["status"], "active");

    let traits = r#"{"mercy":0.8}"#;
    let influence = r#"{"influence":2}"#;
    let payload = r#"{"title":"Harbor War"}"#;
    laravel::db::query!(
        "INSERT INTO actors (universe_id, name, archetype, traits, is_alive, life_stage, birth_tick, metrics)
         VALUES ({universe_id}, 'Mara', 'navigator', {traits}::json, TRUE, 'adult', 0, {influence}::json)"
    )
    .insert()
    .await
    .expect("actor");
    laravel::db::query!(
        "INSERT INTO chronicles (universe_id, from_tick, to_tick, type, content, importance, raw_payload)
         VALUES ({universe_id}, 1, 2, 'battle', 'The harbor held.', 0.7, {payload}::json)"
    )
    .insert()
    .await
    .expect("chronicle");

    let actors = app.get(&format!("/api/worldos/universes/{universe_id}/actors")).await;
    actors.assert_ok();
    let actors_body: Value = actors.json();
    assert_eq!(actors_body["data"][0]["name"], "Mara");
    assert_eq!(actors_body["data"][0]["alignment"], "Mercy");

    let chronicles = app.get(&format!("/api/worldos/universes/{universe_id}/chronicles")).await;
    chronicles.assert_ok();
    let chronicles_body: Value = chronicles.json();
    assert_eq!(chronicles_body["data"][0]["title"], "Harbor War");
    assert_eq!(chronicles_body["data"][0]["type"], "conflict");

    let metrics = app.get(&format!("/api/worldos/universes/{universe_id}/metrics")).await;
    metrics.assert_ok();
    let metrics_body: Value = metrics.json();
    assert_eq!(metrics_body["data"]["actor_count"], 1);
    assert_eq!(metrics_body["data"]["chronicle_count"], 1);

    let toggled = app
        .post(&format!("/api/worldos/universes/{universe_id}/toggle-status"))
        .header("authorization", format!("Bearer {token}"))
        .await;
    toggled.assert_ok();
    let toggled_body: Value = toggled.json();
    assert_eq!(toggled_body["new_status"], "inactive");
}
