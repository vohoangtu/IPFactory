use laravel::testing::prelude::*;

fn enabled() -> bool {
    std::env::var("ORCHESTRATOR_DATABASE_URL")
        .ok()
        .is_some_and(|url| !url.is_empty())
}

async fn schema() {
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
        "CREATE TABLE IF NOT EXISTS chronicles (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            from_tick bigint NOT NULL,
            to_tick bigint NULL,
            type varchar(64) NOT NULL DEFAULT 'chronicle',
            content text NULL,
            animation_script json NULL,
            importance double precision NULL,
            actor_id bigint NULL,
            world_event_id uuid NULL,
            raw_payload json NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("chronicles");
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS actor_id bigint NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS world_event_id uuid NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS animation_script json NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS importance double precision NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS created_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS updated_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE chronicles ADD COLUMN IF NOT EXISTS raw_payload json NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS narratives (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            tick_born bigint NOT NULL,
            story text NOT NULL,
            virality double precision NOT NULL DEFAULT 1,
            is_active boolean NOT NULL DEFAULT true,
            news_headline varchar(255) NULL,
            news_slogan varchar(255) NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("narratives");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS users (
            id bigserial PRIMARY KEY,
            name varchar(255) NOT NULL,
            email varchar(255) NOT NULL UNIQUE,
            password varchar(255) NOT NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("users");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS personal_access_tokens (
            id bigserial PRIMARY KEY,
            tokenable_type varchar(255) NOT NULL,
            tokenable_id bigint NOT NULL,
            name text NOT NULL,
            token varchar(64) NOT NULL UNIQUE,
            abilities text NULL,
            last_used_at timestamp NULL,
            expires_at timestamp NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("tokens");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS achievements (
            id bigserial PRIMARY KEY,
            code varchar(255) NOT NULL UNIQUE,
            name varchar(255) NOT NULL,
            description text NULL,
            category varchar(64) NOT NULL,
            icon varchar(255) NULL,
            rarity varchar(64) NOT NULL DEFAULT 'common',
            sort_order integer NOT NULL DEFAULT 0
        )"
    )
    .insert()
    .await
    .expect("achievements");
    laravel::db::query!("ALTER TABLE achievements ADD COLUMN IF NOT EXISTS conditions json")
        .insert()
        .await
        .ok();
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS universe_achievements (
            id bigserial PRIMARY KEY,
            achievement_id bigint NOT NULL,
            universe_id bigint NOT NULL,
            UNIQUE (achievement_id, universe_id)
        )"
    )
    .insert()
    .await
    .expect("unlocks");
    laravel::db::query!("ALTER TABLE universe_achievements ADD COLUMN IF NOT EXISTS unlocked_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE universe_achievements ADD COLUMN IF NOT EXISTS created_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE universe_achievements ADD COLUMN IF NOT EXISTS updated_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS user_claims (
            id bigserial PRIMARY KEY,
            user_id bigint NOT NULL,
            achievement_id bigint NOT NULL,
            universe_id bigint NULL,
            claimed_at timestamp NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("claims");
}

#[laravel::test]
async fn webhook_persists_a_chronicle_and_claim_requires_an_unlock(app: laravel::Application) {
    if !enabled() {
        return;
    }
    schema().await;
    unsafe { std::env::set_var("LOOM_SHARED_SECRET", "test-loom-secret") };

    app.post("/api/narrative-loom/webhook")
        .json(serde_json::json!({"type": "pipeline_error"}))
        .await
        .assert_status(401);

    let ignored = app
        .post("/api/narrative-loom/webhook")
        .header("x-loom-secret", "test-loom-secret")
        .json(serde_json::json!({"type": "pipeline_error"}))
        .await;
    ignored.assert_ok();
    assert_eq!(ignored.json()["action"], "ignored");

    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS slug varchar(255)")
        .insert()
        .await
        .ok();
    let slug = format!("harbor-{world_placeholder}", world_placeholder = std::process::id());
    let world = laravel::db::query!("INSERT INTO worlds (name, slug) VALUES ('Harbor', {slug}) RETURNING id")
        .select_one_as::<Id>()
        .await
        .expect("world")
        .expect("id");
    let world_id = world.id;
    laravel::db::query!(
        "SELECT setval(pg_get_serial_sequence('universes', 'id'), (SELECT COALESCE(MAX(id), 1) FROM universes)) AS id"
    )
    .select_one_as::<Id>()
    .await
    .ok();
    laravel::db::query!("INSERT INTO universes (world_id, name) VALUES ({world_id}, 'Harbor')")
        .insert()
        .await
        .expect("universe");

    let saved = app
        .post("/api/worldos/narrative-loom/webhook")
        .header("x-loom-secret", "test-loom-secret")
        .json(serde_json::json!({
            "type": "pipeline_done",
            "world_id": world_id,
            "task_id": "task-1",
            "tick_start": 1,
            "tick_end": 2,
            "final_prose": "The harbor held.",
            "news_headline": "Harbor holds",
            "news_slogan": "still"
        }))
        .await;
    saved.assert_ok();
    let body = saved.json();
    assert_eq!(body["ok"], true);
    assert!(body["chronicle_id"].as_i64().unwrap() > 0);

    #[derive(laravel::db::FromRow)]
    struct Story {
        story: String,
    }
    let story = laravel::db::query!("SELECT story FROM narratives ORDER BY id DESC LIMIT 1")
        .select_one_as::<Story>()
        .await
        .expect("story")
        .expect("row");
    assert_eq!(story.story, "Harbor holds — still");

    let email = format!("claim-{}-{}@example.com", std::process::id(), world_id);
    let registered = app
        .post("/api/auth/register")
        .json(serde_json::json!({
            "name": "Claim",
            "email": email,
            "password": "correct-horse",
            "password_confirmation": "correct-horse"
        }))
        .await;
    registered.assert_status(201);
    let token = registered.json()["access_token"].as_str().unwrap().to_string();
    let universe_id = body["universe_id"].as_i64().unwrap();
    laravel::db::query!(
        "INSERT INTO achievements (code, name, category, rarity, sort_order)
         VALUES ({email}, 'Harbor Medal', 'survival', 'rare', 1)
         ON CONFLICT (code) DO NOTHING"
    )
    .insert()
    .await
    .expect("medal");
    #[derive(laravel::db::FromRow)]
    struct Id {
        id: i64,
    }
    let medal = laravel::db::query!("SELECT id FROM achievements WHERE code = {email}")
        .select_one_as::<Id>()
        .await
        .expect("medal id")
        .expect("row");
    let denied = app
        .post(format!("/api/worldos/universes/{universe_id}/achievements/{}/claim", medal.id))
        .header("authorization", format!("Bearer {token}"))
        .await;
    denied.assert_status(403);

    laravel::db::query!(
        "INSERT INTO universe_achievements (achievement_id, universe_id) VALUES ({medal.id}, {universe_id})"
    )
    .insert()
    .await
    .expect("unlock");
    let claimed = app
        .post(format!("/api/worldos/universes/{universe_id}/achievements/{}/claim", medal.id))
        .header("authorization", format!("Bearer {token}"))
        .await;
    claimed.assert_ok();
    assert_eq!(claimed.json()["message"], "Claimed successfully");

    let code = format!("tick-{world_id}");
    let conditions = r#"{"tick":{"op":"gte","value":0}}"#;
    laravel::db::query!(
        "INSERT INTO achievements (code, name, category, rarity, sort_order, conditions)
         VALUES ({code}, 'First tick', 'discovery', 'common', 2, {conditions}::json)
         ON CONFLICT (code) DO UPDATE SET conditions = EXCLUDED.conditions"
    )
    .insert()
    .await
    .expect("rule");
    let evaluated = app
        .post(format!("/api/worldos/universes/{universe_id}/achievements/evaluate"))
        .header("authorization", format!("Bearer {token}"))
        .await;
    evaluated.assert_ok();
    let codes = evaluated.json()["unlocked"].as_array().unwrap().clone();
    assert!(codes.iter().any(|item| item.as_str() == Some(code.as_str())));

    let progress = app
        .get(format!("/api/worldos/universes/{universe_id}/progression"))
        .header("authorization", format!("Bearer {token}"))
        .await;
    progress.assert_ok();
    assert!(progress.json()["timeline"].is_array());

    app.get("/api/loom/health").await.assert_status(401);
}
