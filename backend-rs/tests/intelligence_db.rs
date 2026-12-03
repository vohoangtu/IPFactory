use laravel::testing::prelude::*;

fn enabled() -> bool {
    std::env::var("ORCHESTRATOR_DATABASE_URL")
        .ok()
        .is_some_and(|url| !url.is_empty())
}

async fn schema() {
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
        "CREATE TABLE IF NOT EXISTS ai_settings (
            id bigserial PRIMARY KEY,
            key varchar(255) NOT NULL UNIQUE,
            value text NULL,
            \"group\" varchar(255) NOT NULL DEFAULT 'general',
            description varchar(255) NULL,
            is_secret boolean NOT NULL DEFAULT false,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("settings");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS ai_key_pool (
            id bigserial PRIMARY KEY,
            provider varchar(255) NOT NULL,
            label varchar(255) NULL,
            key_encrypted text NOT NULL,
            model_group varchar(255) NULL,
            tier varchar(32) NOT NULL DEFAULT 'free',
            level integer NOT NULL DEFAULT 1,
            is_free boolean NOT NULL DEFAULT true,
            usage_count integer NOT NULL DEFAULT 0,
            status varchar(32) NOT NULL DEFAULT 'active',
            last_used_at timestamp NULL,
            cooldown_until timestamp NULL,
            metadata json NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("keys");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS ai_provider_models (
            id bigserial PRIMARY KEY,
            provider varchar(255) NOT NULL,
            model_name varchar(255) NOT NULL UNIQUE,
            display_name varchar(255) NOT NULL,
            is_active boolean NOT NULL DEFAULT true,
            metadata json NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("models");
    laravel::db::query!(
        "CREATE TABLE IF NOT EXISTS ai_logs (
            id bigserial PRIMARY KEY,
            feature varchar(255) NOT NULL,
            driver varchar(255) NOT NULL,
            model varchar(255) NULL,
            input json NULL,
            output json NULL,
            latency_ms integer NULL,
            status varchar(32) NOT NULL DEFAULT 'success',
            error_message text NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("logs");
}

#[laravel::test]
async fn settings_keys_models_and_logs(app: laravel::Application) {
    if !enabled() {
        return;
    }
    schema().await;
    let email = format!("intel-{}@example.com", std::process::id());
    unsafe { std::env::set_var("ADMIN_EMAILS", &email) };
    laravel::db::query!("DELETE FROM personal_access_tokens WHERE name = 'auth_token' AND tokenable_id IN (SELECT id FROM users WHERE email = {email})")
        .update()
        .await
        .ok();
    laravel::db::query!("DELETE FROM users WHERE email = {email}")
        .update()
        .await
        .expect("clear user");

    let created = app
        .post("/api/auth/register")
        .json(serde_json::json!({
            "name": "Intel",
            "email": email,
            "password": "correct-horse",
            "password_confirmation": "correct-horse"
        }))
        .await;
    created.assert_status(201);
    let token = created.json()["access_token"].as_str().unwrap().to_string();
    let auth = format!("Bearer {token}");

    laravel::db::query!(
        "INSERT INTO ai_settings (key, value, \"group\", is_secret, created_at, updated_at)
         VALUES ('pool.secret', 'sk-hidden', 'general', true, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, is_secret = true"
    )
    .insert()
    .await
    .expect("seed setting");
    laravel::db::query!("DELETE FROM ai_settings WHERE key LIKE 'drivers.%'")
        .update()
        .await
        .ok();
    laravel::db::query!(
        "INSERT INTO ai_settings (key, value, \"group\", is_secret, created_at, updated_at)
         VALUES ('drivers.openai.api_key', 'legacy', 'provider', true, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("legacy");

    app.get("/api/ai-settings").await.assert_status(401);
    app.get("/api/ai-logs").await.assert_status(401);
    app.get("/api/ai-key-pool").await.assert_status(401);
    let listed = app.get("/api/ai-settings").header("authorization", &auth).await;
    listed.assert_ok();
    let rows = listed.json();
    let secret = rows.as_array().unwrap().iter().find(|row| row["key"] == "pool.secret").unwrap();
    assert_eq!(secret["value"], "********");
    assert!(rows.as_array().unwrap().iter().all(|row| !row["key"].as_str().unwrap().starts_with("drivers.")));

    let denied = app
        .post("/api/ai-settings/update")
        .json(serde_json::json!({"key": "use_pool", "value": false}))
        .await;
    denied.assert_status(401);

    app.post("/api/ai-settings/update")
        .header("authorization", &auth)
        .json(serde_json::json!({"key": "drivers.openai.api_key", "value": "nope"}))
        .await
        .assert_status(422);
    app.post("/api/ai-settings/update")
        .header("authorization", &auth)
        .json(serde_json::json!({"key": "use_pool", "value": false}))
        .await
        .assert_ok();
    let after = app.get("/api/ai-settings").header("authorization", &auth).await.json();
    let pool = after.as_array().unwrap().iter().find(|row| row["key"] == "use_pool").unwrap();
    assert_eq!(pool["value"], true);
    assert!(after.as_array().unwrap().iter().all(|row| row["key"] != "drivers.openai.api_key"));

    let drivers = app.get("/api/ai-settings/drivers").header("authorization", &auth).await;
    drivers.assert_ok();
    assert!(drivers.json().as_array().unwrap().iter().any(|name| name == "pool"));

    let key = app
        .post("/api/ai-key-pool")
        .header("authorization", &auth)
        .json(serde_json::json!({
            "provider": "openai",
            "label": "lab",
            "key": "sk-live-9876",
            "tier": "premium",
            "metadata": {"model": "gpt-4o"}
        }))
        .await;
    key.assert_status(201);
    let key_body = key.json();
    assert_eq!(key_body["key_preview"], "********9876");
    assert!(key_body.get("key_encrypted").is_none());
    assert_eq!(key_body["is_free"], false);
    let key_id = key_body["id"].as_i64().unwrap();

    let keys = app.get("/api/ai-key-pool").header("authorization", &auth).await.json();
    assert!(keys.as_array().unwrap().iter().any(|row| row["id"] == key_id));

    let model = app
        .post("/api/ai-provider-models")
        .header("authorization", &auth)
        .json(serde_json::json!({
            "provider": "openai",
            "model_name": format!("gpt-test-{}", std::process::id()),
            "display_name": "GPT test"
        }))
        .await;
    model.assert_status(201);
    assert_eq!(model.json()["is_active"], true);

    laravel::db::query!("DELETE FROM ai_logs").update().await.expect("clear logs");
    laravel::db::query!(
        "INSERT INTO ai_logs (feature, driver, model, input, output, latency_ms, status, created_at, updated_at)
         VALUES ('narrative', 'openai', 'gpt-4o', '{{\"model\":\"gpt-4o\"}}'::json, '{{}}'::json, 120, 'success', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("log");
    let logs = app.get("/api/ai-logs?driver=openai&status=success&search=gpt&page=1&limit=15").header("authorization", &auth).await;
    logs.assert_ok();
    let page = logs.json();
    assert_eq!(page["total"], 1);
    assert_eq!(page["current_page"], 1);
    assert_eq!(page["data"][0]["model"], "gpt-4o");
    let stats = app.get("/api/ai-logs/stats").header("authorization", &auth).await.json();
    assert_eq!(stats["total_requests"], 1);
    assert_eq!(stats["success_rate"], 100.0);
    assert_eq!(stats["avg_latency"], 120);

    app.delete("/api/ai-logs/clear")
        .header("authorization", &auth)
        .await
        .assert_ok();
    let empty = app.get("/api/ai-logs/stats").header("authorization", &auth).await.json();
    assert_eq!(empty["total_requests"], 0);

    app.get("/api/apex/settings").await.assert_status(401);
    let apex = app.get("/api/apex/settings").header("authorization", &auth).await;
    apex.assert_ok();
    let grouped = apex.json();
    assert!(grouped["general"].is_array());
    assert!(grouped["entropy"].is_array());

    app.post("/api/ai-settings/import")
        .header("authorization", &auth)
        .await
        .assert_ok();
    app.post("/api/ai-settings/import-loom-agents")
        .header("authorization", &auth)
        .await
        .assert_ok();
    let agents = app.get("/api/ai-settings/loom-agents").header("authorization", &auth).await.json();
    assert!(agents.as_array().unwrap().iter().any(|row| row["agent_name"] == "chief_editor"));

    let probe = app
        .post("/api/ai-settings/diagnostics")
        .header("authorization", &auth)
        .json(serde_json::json!({"driver": "openai", "prompt": "ping"}))
        .await;
    probe.assert_status(500);
    assert_eq!(probe.json()["status"], "error");

    app.get("/api/ai-settings/loom-key").await.assert_status(503);

    let ws = app.post("/api/worldos/centrifugo/token").await;
    if std::env::var("CENTRIFUGO_SECRET").ok().is_some_and(|secret| !secret.is_empty()) {
        ws.assert_ok();
        assert_eq!(ws.json()["token"].as_str().unwrap().split('.').count(), 3);
    } else {
        ws.assert_status(503);
    }

    let health = app.get("/api/worldos/service-status").await;
    health.assert_ok();
    assert_eq!(health.json()["services"]["database"]["status"], "ok");
}
