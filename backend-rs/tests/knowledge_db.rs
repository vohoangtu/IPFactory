use laravel::testing::prelude::*;

fn enabled() -> bool {
    std::env::var("ORCHESTRATOR_DATABASE_URL")
        .ok()
        .is_some_and(|url| !url.is_empty())
}

#[laravel::test]
async fn wiki_actor_and_loom_reads(app: laravel::Application) {
    if !enabled() {
        return;
    }
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS worlds (
            id bigserial PRIMARY KEY,
            name varchar(255) NOT NULL,
            slug varchar(255) NULL,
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
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS current_genre varchar(255) NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS axiom json NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS origin varchar(255) NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS is_autonomic boolean NOT NULL DEFAULT false")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS created_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS updated_at timestamp NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE worlds ADD COLUMN IF NOT EXISTS global_tick bigint NOT NULL DEFAULT 0")
        .insert()
        .await
        .ok();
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
        "CREATE TABLE IF NOT EXISTS actors (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            name varchar(255) NOT NULL,
            archetype varchar(255) NOT NULL,
            traits json NOT NULL DEFAULT '{{}}',
            is_alive boolean NOT NULL DEFAULT true,
            biography text NULL,
            metrics json NULL
        )"
    )
    .insert()
    .await
    .expect("actors");
    laravel::db::query!("ALTER TABLE actors ADD COLUMN IF NOT EXISTS biography text NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE actors ADD COLUMN IF NOT EXISTS life_stage varchar(32) NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE actors ADD COLUMN IF NOT EXISTS birth_tick bigint NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE universes ADD COLUMN IF NOT EXISTS forked_at_tick bigint NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!("ALTER TABLE actors ADD COLUMN IF NOT EXISTS death_tick bigint NULL")
        .insert()
        .await
        .ok();
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS chronicles (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            from_tick bigint NOT NULL,
            to_tick bigint NULL,
            type varchar(64) NOT NULL DEFAULT 'chronicle',
            content text NULL,
            actor_id bigint NULL,
            world_event_id uuid NULL,
            importance double precision NULL,
            raw_payload json NULL
        )"
    )
    .insert()
    .await
    .expect("chronicles");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS agent_decisions (
            id bigserial PRIMARY KEY,
            actor_id bigint NOT NULL,
            universe_id bigint NULL,
            tick integer NOT NULL DEFAULT 0,
            action_type varchar(255) NULL,
            utility_score double precision NULL,
            reasoning text NULL,
            confidence double precision NULL,
            impact json NULL,
            context_snapshot json NULL
        )"
    )
    .insert()
    .await
    .expect("decisions");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS legendary_agents (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            name varchar(255) NOT NULL,
            archetype varchar(255) NOT NULL,
            fate_tags json NOT NULL DEFAULT '[]',
            biography text NULL
        )"
    )
    .insert()
    .await
    .expect("agents");

    let slug = format!("wiki-{}", std::process::id());
    let world = laravel::db::query!("INSERT INTO worlds (name, slug, global_tick) VALUES ('Wiki', {slug}, 4) RETURNING id")
        .select_one_as::<Id>()
        .await
        .expect("world")
        .expect("id");
    let world_id = world.id;
    let universe = laravel::db::query!(
        "INSERT INTO universes (world_id, name, current_tick, entropy, structural_coherence, state_vector)
         VALUES ({world_id}, 'Wiki', 4, 0.2, 0.8, '{{\"fields\":{{\"wind\":1}},\"zones\":[1]}}'::json) RETURNING id"
    )
    .select_one_as::<Id>()
    .await
    .expect("universe")
    .expect("id");
    let universe_id = universe.id;
    let actor = laravel::db::query!(
        "INSERT INTO actors (universe_id, name, archetype, traits, biography, metrics, is_alive)
         VALUES ({universe_id}, 'Aria of Wiki', 'sage', '{{\"wisdom\":0.9}}'::json, 'Keeper of the harbor', '{{\"influence\":3}}'::json, true)
         RETURNING id"
    )
    .select_one_as::<Id>()
    .await
    .expect("actor")
    .expect("id");
    laravel::db::query!(
        "INSERT INTO chronicles (universe_id, from_tick, to_tick, type, content)
         VALUES ({universe_id}, 1, 2, 'chronicle', 'Aria of Wiki kept the tide')"
    )
    .insert()
    .await
    .expect("chronicle");
    laravel::db::query!(
        "INSERT INTO legendary_agents (universe_id, name, archetype, fate_tags, biography)
         VALUES ({universe_id}, 'Aria of Wiki', 'sage', '[\"tide\"]'::json, 'Keeper')"
    )
    .insert()
    .await
    .expect("legend");

    let axioms = app.get("/api/wiki/axioms").await;
    axioms.assert_ok();
    assert!(axioms.json()["data"].as_array().unwrap().iter().any(|item| item["id"] == "physics.gravity"));

    let found = app.get(format!("/api/wiki/{universe_id}/search?q=Aria")).await;
    found.assert_ok();
    assert_eq!(found.json()["data"]["actors"][0]["name"], "Aria of Wiki");

    let page = app.get(format!("/api/wiki/{universe_id}/actor/{}", actor.id)).await;
    page.assert_ok();
    assert_eq!(page.json()["data"]["actor"]["biography"], "Keeper of the harbor");

    let detail = app.get(format!("/api/worldos/actors/{}", actor.id)).await;
    detail.assert_ok();
    assert_eq!(detail.json()["data"]["alignment"], "Wisdom");

    let omen = app.get(format!("/api/universes/{universe_id}/omen-context")).await;
    omen.assert_ok();
    assert_eq!(omen.json()["top_actors"][0]["name"], "Aria of Wiki");

    let listed = app.get(format!("/api/loom/v1/narrative/chronicles?universe_id={universe_id}")).await;
    listed.assert_ok();
    assert_eq!(listed.json()["total"], 1);

    let snapshot = app.get(format!("/api/loom/v1/narrative/state-snapshot/{world_id}")).await;
    snapshot.assert_ok();
    assert_eq!(snapshot.json()["global_tick"], 4);
    assert_eq!(snapshot.json()["universes"][0]["state_vector_summary"]["zones_count"], 1);
}

#[derive(laravel::db::FromRow)]
struct Id {
    id: i64,
}
