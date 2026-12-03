//! Biến cố đời actor. Tick ghi câu cố định ngay. Loom điền câu sau, không chặn mô phỏng.

use laravel::db::{self, FromRow};
use serde_json::{json, Value};

pub fn fallback(tick: i64) -> String {
    format!("T{tick}: biến cố đã ghi.")
}

pub fn choose(tick: i64, prose: Option<&str>) -> String {
    let fallback = fallback(tick);
    match prose.map(str::trim).filter(|text| !text.is_empty()) {
        Some(text) => text.to_string(),
        None => fallback,
    }
}

async fn ensure() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE IF NOT EXISTS life_events (
            id bigserial PRIMARY KEY,
            universe_id bigint NOT NULL,
            actor_id bigint NOT NULL,
            tick bigint NOT NULL,
            status varchar(32) NOT NULL DEFAULT 'queued',
            attempts integer NOT NULL DEFAULT 0,
            content text NULL,
            created_at timestamp NULL
        )"
    )
    .insert()
    .await?;
    let _ = db::query!("CREATE UNIQUE INDEX IF NOT EXISTS life_events_actor_tick ON life_events (actor_id, tick)")
        .insert()
        .await;
    Ok(())
}

pub async fn enqueue(universe_id: i64, actor_id: i64, tick: i64) -> laravel::Result<()> {
    ensure().await?;
    db::query!(
        "INSERT INTO life_events (universe_id, actor_id, tick, status, attempts, created_at)
         VALUES ({universe_id}, {actor_id}, {tick}, 'queued', 0, CURRENT_TIMESTAMP)
         ON CONFLICT (actor_id, tick) DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

/// Gọi Loom ngoài tick. Lỗi hoặc không có URL thì giữ câu cố định.
pub async fn dispatch() -> laravel::Result<u32> {
    ensure().await?;
    let loom = std::env::var("LOOM_URL").unwrap_or_default();
    if loom.trim().is_empty() {
        return Ok(0);
    }
    #[derive(FromRow)]
    struct Row {
        id: i64,
        universe_id: i64,
        actor_id: i64,
        tick: i64,
        attempts: i32,
    }
    let rows = db::query!(
        "SELECT id, universe_id, actor_id, tick, attempts FROM life_events
         WHERE status = 'queued' ORDER BY id LIMIT 10"
    )
    .select_as::<Row>()
    .await
    .unwrap_or_default();
    let mut written = 0u32;
    for row in rows {
        let id = row.id;
        let attempts = row.attempts + 1;
        let _ = db::query!("UPDATE life_events SET attempts = {attempts} WHERE id = {id}").update().await;
        let url = format!("{}/life-events", loom.trim_end_matches('/'));
        let payload = json!({
            "actor_id": row.actor_id,
            "universe_id": row.universe_id,
            "tick": row.tick,
        })
        .to_string();
        let response = laravel::http::client::post(url)
            .header("content-type", "application/json")
            .body(payload, "application/json")
            .send()
            .await;
        let prose = match response {
            Ok(response) if response.successful() => response.json::<Value>().ok().and_then(|body| {
                body.get("text").and_then(|value| value.as_str()).map(str::to_string)
            }),
            _ => None,
        };
        let text = choose(row.tick, prose.as_deref());
        if prose.is_none() && attempts < 3 {
            continue;
        }
        let actor_id = row.actor_id;
        if let Some(metrics) = db::query!("SELECT metrics::text AS metrics FROM actors WHERE id = {actor_id}")
            .select_one_as::<Metrics>()
            .await
            .ok()
            .flatten()
        {
            let mut object = metrics
                .metrics
                .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                .and_then(|value| value.as_object().cloned())
                .unwrap_or_default();
            object.insert("life_event".into(), json!(text));
            let stored = Value::Object(object).to_string();
            let _ = db::query!("UPDATE actors SET metrics = {stored}::json WHERE id = {actor_id}")
                .update()
                .await;
        }
        let _ = db::query!("UPDATE life_events SET status = 'written', content = {text} WHERE id = {id}")
            .update()
            .await;
        written += 1;
    }
    Ok(written)
}

#[derive(FromRow)]
struct Metrics {
    metrics: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loom_text_replaces_the_fixed_sentence() {
        assert_eq!(fallback(4), "T4: biến cố đã ghi.");
        assert_eq!(choose(4, None), "T4: biến cố đã ghi.");
        assert_eq!(choose(4, Some("  ")), "T4: biến cố đã ghi.");
        assert_eq!(choose(4, Some("Cơn bão đổi bến.")), "Cơn bão đổi bến.");
    }
}
