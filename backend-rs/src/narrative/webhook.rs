use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct IdRow {
    id: i64,
}

/// Ghi chronicle khi Loom báo `pipeline_done`.
/// Cột narrative là `tick_born` như migration, không phải `tick_created` trong controller PHP.
pub async fn receive(body: &Value) -> laravel::Result<Result<Value, u16>> {
    if let Some(post_id) = body.get("social_post_id").and_then(Value::as_i64) {
        let content = body
            .get("final_prose")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .or_else(|| body.get("news_headline").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let universe_id = crate::sim::social::write_post_from_loom(post_id, &content).await?;
        return Ok(match universe_id {
            Some(universe_id) => Ok(json!({"ok": true, "social_post_id": post_id, "universe_id": universe_id})),
            None => Err(404),
        });
    }
    if body.get("type").and_then(Value::as_str) != Some("pipeline_done") {
        return Ok(Ok(json!({"ok": true, "action": "ignored"})));
    }
    let world_id = body.get("world_id").and_then(Value::as_i64).unwrap_or(0);
    let universe = db::query!(
        "SELECT id FROM universes WHERE world_id = {world_id} ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<IdRow>()
    .await?;
    let Some(universe) = universe else {
        return Ok(Err(404));
    };
    let universe_id = universe.id;
    let from_tick = body.get("tick_start").and_then(Value::as_i64).unwrap_or(0);
    let to_tick = body.get("tick_end").and_then(Value::as_i64).unwrap_or(0);
    let content = body.get("final_prose").and_then(Value::as_str).map(str::to_string);
    let animation = match body.get("vfx_config") {
        Some(Value::Null) | None => "null".to_string(),
        Some(value) => value.to_string(),
    };
    let raw = json!({
        "task_id": body.get("task_id").and_then(Value::as_str).unwrap_or(""),
        "news_headline": body.get("news_headline"),
        "news_slogan": body.get("news_slogan"),
        "storyboard": body.get("storyboard"),
        "completed_agents": body.get("completed_agents").cloned().unwrap_or_else(|| json!([])),
    })
    .to_string();
    let existing = db::query!(
        "SELECT id FROM chronicles
         WHERE universe_id = {universe_id} AND from_tick = {from_tick} AND to_tick = {to_tick} AND type = 'loom_chronicle'
         ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<IdRow>()
    .await?;
    let chronicle_id = if let Some(row) = existing {
        let chronicle_id = row.id;
        db::query!(
            "UPDATE chronicles SET
                content = {content},
                animation_script = {animation}::json,
                importance = 0.8,
                raw_payload = {raw}::json,
                updated_at = CURRENT_TIMESTAMP
             WHERE id = {chronicle_id}"
        )
        .update()
        .await?;
        chronicle_id
    } else {
        db::query!(
            "INSERT INTO chronicles
                (universe_id, from_tick, to_tick, type, content, animation_script, importance, raw_payload, created_at, updated_at)
             VALUES
                ({universe_id}, {from_tick}, {to_tick}, 'loom_chronicle', {content}, {animation}::json, 0.8, {raw}::json, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             RETURNING id"
        )
        .select_one_as::<IdRow>()
        .await?
        .ok_or_else(|| laravel::abort(500))?
        .id
    };
    if let Some(headline) = body.get("news_headline").and_then(Value::as_str).filter(|text| !text.is_empty()) {
        let slogan = body.get("news_slogan").and_then(Value::as_str).unwrap_or("");
        let story = if slogan.is_empty() {
            headline.to_string()
        } else {
            format!("{headline} — {slogan}")
        };
        let headline = headline.to_string();
        let slogan = if slogan.is_empty() { None } else { Some(slogan.to_string()) };
        let found = db::query!(
            "SELECT id FROM narratives WHERE universe_id = {universe_id} AND tick_born = {to_tick} ORDER BY id DESC LIMIT 1"
        )
        .select_one_as::<IdRow>()
        .await?;
        if let Some(row) = found {
            let narrative_id = row.id;
            db::query!(
                "UPDATE narratives SET story = {story}, virality = 0.7, is_active = true,
                    news_headline = {headline}, news_slogan = {slogan}, updated_at = CURRENT_TIMESTAMP
                 WHERE id = {narrative_id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO narratives
                    (universe_id, tick_born, story, virality, is_active, news_headline, news_slogan, created_at, updated_at)
                 VALUES
                    ({universe_id}, {to_tick}, {story}, 0.7, true, {headline}, {slogan}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }
    }
    Ok(Ok(json!({
        "ok": true,
        "chronicle_id": chronicle_id,
        "universe_id": universe_id,
    })))
}
