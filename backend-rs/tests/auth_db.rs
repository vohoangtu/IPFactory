//! Chạy khi `ORCHESTRATOR_DATABASE_URL` trỏ tới Postgres trống dành cho test.
//! `cargo test` thường bỏ qua file này ở bước đầu vì biến không có.

use laravel::db::{self, FromRow};
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn login_register_and_reject_a_nameless_ability(app: laravel::Application) {
    let Ok(url) = std::env::var("ORCHESTRATOR_DATABASE_URL") else {
        return;
    };
    if url.is_empty() {
        return;
    }

    db::query!(
        "CREATE TABLE IF NOT EXISTS users (
            id bigserial PRIMARY KEY,
            name varchar(255) NOT NULL,
            email varchar(255) NOT NULL UNIQUE,
            email_verified_at timestamp NULL,
            password varchar(255) NOT NULL,
            remember_token varchar(100) NULL,
            created_at timestamp NULL,
            updated_at timestamp NULL
        )"
    )
    .insert()
    .await
    .expect("users");
    db::query!(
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
    db::query!("DELETE FROM personal_access_tokens").update().await.expect("clear tokens");
    db::query!("DELETE FROM users").update().await.expect("clear users");

    let created = app
        .post("/api/auth/register")
        .json(serde_json::json!({
            "name": "Ada",
            "email": "ada@example.com",
            "password": "correct-horse",
            "password_confirmation": "correct-horse"
        }))
        .await;
    created.assert_status(201);
    let body: Value = created.json();
    let token = body["access_token"].as_str().expect("access_token");
    assert!(token.contains('|'));
    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["user"]["email"], "ada@example.com");
    assert!(body["user"].get("password").is_none());

    #[derive(FromRow)]
    struct Ability {
        abilities: String,
        last_used_at: Option<String>,
    }
    let stored = db::query!("SELECT abilities, last_used_at::text AS last_used_at FROM personal_access_tokens")
        .select_one_as::<Ability>()
        .await
        .expect("read token")
        .expect("row");
    assert_eq!(stored.abilities, "[\"*\"]");
    assert!(stored.last_used_at.is_none());

    let me = app
        .get("/api/auth/me")
        .header("authorization", format!("Bearer {token}"))
        .await;
    me.assert_ok();
    let me_body: Value = me.json();
    assert_eq!(me_body["email"], "ada@example.com");

    let denied = app
        .post("/api/auth/login")
        .json(serde_json::json!({ "email": "ada@example.com", "password": "nope" }))
        .await;
    denied.assert_status(401);

    app.post("/api/auth/logout")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    app.get("/api/auth/me")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);
}
