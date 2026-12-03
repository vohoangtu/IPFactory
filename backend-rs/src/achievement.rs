use laravel::db::{self, FromRow};
use serde_json::{json, Value};

#[derive(FromRow)]
struct AchievementRow {
    id: i64,
    code: String,
    name: String,
    description: Option<String>,
    category: String,
    icon: Option<String>,
    rarity: String,
}

#[derive(FromRow)]
struct IdRow {
    id: i64,
}

pub async fn list(universe_id: i64, user_id: i64) -> laravel::Result<Option<Value>> {
    if !universe_exists(universe_id).await? {
        return Ok(None);
    }
    let rows = db::query!(
        "SELECT id, code, name, description, category, icon, rarity
         FROM achievements ORDER BY sort_order, id"
    )
    .select_as::<AchievementRow>()
    .await?;
    let unlocked = db::query!(
        "SELECT achievement_id AS id FROM universe_achievements WHERE universe_id = {universe_id}"
    )
    .select_as::<IdRow>()
    .await?;
    let claimed = db::query!(
        "SELECT achievement_id AS id FROM user_claims WHERE universe_id = {universe_id} AND user_id = {user_id}"
    )
    .select_as::<IdRow>()
    .await?;
    let unlocked_ids: Vec<i64> = unlocked.into_iter().map(|row| row.id).collect();
    let claimed_ids: Vec<i64> = claimed.into_iter().map(|row| row.id).collect();
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "id": row.id,
                "code": row.code,
                "name": row.name,
                "description": row.description,
                "category": row.category,
                "icon": row.icon,
                "rarity": row.rarity,
                "unlocked": unlocked_ids.contains(&row.id),
                "claimed": claimed_ids.contains(&row.id),
            })
        })
        .collect();
    let total = items.len() as i64;
    Ok(Some(json!({
        "achievements": items,
        "stats": {
            "total": total,
            "unlocked": unlocked_ids.len() as i64,
            "claimed": claimed_ids.len() as i64,
        }
    })))
}

pub async fn claim(universe_id: i64, achievement_id: i64, user_id: i64) -> laravel::Result<Result<Value, u16>> {
    if !universe_exists(universe_id).await? {
        return Ok(Err(404));
    }
    let achievement = db::query!(
        "SELECT id, code, name, description, category, icon, rarity FROM achievements WHERE id = {achievement_id}"
    )
    .select_one_as::<AchievementRow>()
    .await?;
    let Some(achievement) = achievement else {
        return Ok(Err(404));
    };
    let unlocked = db::query!(
        "SELECT id FROM universe_achievements WHERE universe_id = {universe_id} AND achievement_id = {achievement_id}"
    )
    .select_one_as::<IdRow>()
    .await?;
    if unlocked.is_none() {
        return Ok(Err(403));
    }
    let existing = db::query!(
        "SELECT id FROM user_claims WHERE user_id = {user_id} AND achievement_id = {achievement_id} AND universe_id = {universe_id}"
    )
    .select_one_as::<IdRow>()
    .await?;
    if existing.is_some() {
        return Ok(Err(409));
    }
    db::query!(
        "INSERT INTO user_claims (user_id, achievement_id, universe_id, claimed_at, created_at, updated_at)
         VALUES ({user_id}, {achievement_id}, {universe_id}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(Ok(json!({
        "message": "Claimed successfully",
        "achievement": {"id": achievement.id, "code": achievement.code, "name": achievement.name}
    })))
}

#[derive(FromRow)]
struct RuleRow {
    id: i64,
    code: String,
    category: String,
    #[db(json)]
    conditions: Option<Value>,
}

#[derive(FromRow)]
struct UniverseState {
    current_tick: i64,
    entropy: f64,
    epoch: i32,
    world_id: i64,
}

pub async fn evaluate(universe_id: i64) -> laravel::Result<Option<Value>> {
    let Some(state) = load_state(universe_id).await? else {
        return Ok(None);
    };
    let rules = db::query!(
        "SELECT id, code, category, conditions FROM achievements ORDER BY sort_order, id"
    )
    .select_as::<RuleRow>()
    .await?;
    let mut unlocked = Vec::new();
    let snapshot = json!({
        "tick": state.current_tick,
        "entropy": state.entropy,
        "epoch": state.epoch.to_string(),
        "actor_count": count_actors(universe_id).await,
        "technology_count": 0,
        "event_count": count_events(universe_id).await,
        "scar_count": 0,
        "civilization_count": 0,
    });
    for rule in &rules {
        if already_unlocked(universe_id, rule.id).await? {
            continue;
        }
        let _ = &rule.category;
        if matches_rule(rule.conditions.as_ref().unwrap_or(&json!({})), &snapshot) {
            db::query!(
                "INSERT INTO universe_achievements (achievement_id, universe_id, unlocked_at, created_at, updated_at)
                 VALUES ({rule.id}, {universe_id}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
                 ON CONFLICT (achievement_id, universe_id) DO NOTHING"
            )
            .insert()
            .await?;
            unlocked.push(rule.code.clone());
        }
    }
    Ok(Some(json!({
        "unlocked": unlocked,
        "message": "Evaluation complete",
    })))
}

pub async fn progression(universe_id: i64) -> laravel::Result<Option<Value>> {
    let Some(state) = load_state(universe_id).await? else {
        return Ok(None);
    };
    let mut timeline = epochs(state.world_id).await;
    timeline.extend(events(universe_id).await);
    timeline.sort_by_key(|item| item.get("tick").and_then(Value::as_i64).unwrap_or(0));
    Ok(Some(json!({
        "timeline": timeline,
        "stats": {
            "total_discoveries": 0,
            "total_scars": timeline.iter().filter(|item| item["type"] == "scar").count() as i64,
            "total_celebrities": 0,
            "current_epoch": state.epoch.to_string(),
        }
    })))
}

async fn count_actors(universe_id: i64) -> i64 {
    optional_total(
        db::query!("SELECT COUNT(*)::bigint AS total FROM actors WHERE universe_id = {universe_id}")
            .select_one_as::<Total>()
            .await,
    )
}

async fn count_events(universe_id: i64) -> i64 {
    optional_total(
        db::query!("SELECT COUNT(*)::bigint AS total FROM world_events WHERE universe_id = {universe_id}")
            .select_one_as::<Total>()
            .await,
    )
}

fn optional_total(result: laravel::Result<Option<Total>>) -> i64 {
    result.ok().flatten().map(|row| row.total).unwrap_or(0)
}

#[derive(FromRow)]
struct Total {
    total: i64,
}

async fn load_state(universe_id: i64) -> laravel::Result<Option<UniverseState>> {
    db::query!(
        "SELECT current_tick, entropy, epoch, world_id FROM universes WHERE id = {universe_id}"
    )
    .select_one_as::<UniverseState>()
    .await
}

async fn already_unlocked(universe_id: i64, achievement_id: i64) -> laravel::Result<bool> {
    let row = db::query!(
        "SELECT id FROM universe_achievements WHERE universe_id = {universe_id} AND achievement_id = {achievement_id}"
    )
    .select_one_as::<IdRow>()
    .await?;
    Ok(row.is_some())
}

async fn epochs(world_id: i64) -> Vec<Value> {
    #[derive(FromRow)]
    struct EpochRow {
        name: String,
        description: Option<String>,
        start_tick: i64,
    }
    let rows = db::query!(
        "SELECT name, description, start_tick FROM epochs WHERE world_id = {world_id} ORDER BY start_tick"
    )
    .select_as::<EpochRow>()
    .await
    .unwrap_or_default();
    rows.into_iter()
        .map(|row| {
            json!({
                "tick": row.start_tick,
                "type": "epoch",
                "label": row.name,
                "description": row.description.unwrap_or_default(),
                "claimable": false,
            })
        })
        .collect()
}

async fn events(universe_id: i64) -> Vec<Value> {
    #[derive(FromRow)]
    struct EventRow {
        tick: i32,
        kind: String,
        payload: Option<String>,
    }
    let rows = db::query!(
        "SELECT tick, type AS kind, payload::text AS payload FROM world_events WHERE universe_id = {universe_id}"
    )
    .select_as::<EventRow>()
    .await
    .unwrap_or_default();
    rows.into_iter()
        .map(|row| {
            let payload = row.payload.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok());
            let label = payload
                .as_ref()
                .and_then(|value| value.get("name"))
                .and_then(Value::as_str)
                .unwrap_or(row.kind.as_str())
                .to_string();
            let severity = payload
                .as_ref()
                .and_then(|value| value.get("severity"))
                .and_then(Value::as_str)
                .unwrap_or("normal");
            json!({
                "tick": row.tick,
                "type": "scar",
                "label": label,
                "severity": severity,
                "claimable": false,
            })
        })
        .collect()
}

fn matches_rule(conditions: &Value, state: &Value) -> bool {
    let Some(rules) = conditions.as_object() else {
        return true;
    };
    rules.iter().all(|(key, expected)| {
        let actual = state.get(key).cloned().unwrap_or(Value::Null);
        match expected {
            Value::Object(spec) => compare(
                spec.get("op").and_then(Value::as_str).unwrap_or("eq"),
                &actual,
                spec.get("value").unwrap_or(&Value::Null),
            ),
            other => actual == *other,
        }
    })
}

fn compare(op: &str, actual: &Value, expected: &Value) -> bool {
    match op {
        "gte" => number(actual) >= number(expected),
        "lte" => number(actual) <= number(expected),
        "in" => expected.as_array().is_some_and(|items| items.iter().any(|item| item == actual)),
        "contains" => actual.as_array().is_some_and(|items| items.iter().any(|item| item == expected)),
        _ => actual == expected || number(actual) == number(expected) && actual.is_number() && expected.is_number(),
    }
}

fn number(value: &Value) -> f64 {
    value.as_f64().or_else(|| value.as_i64().map(|item| item as f64)).unwrap_or(0.0)
}

#[cfg(test)]
mod rule_tests {
    use super::*;

    #[test]
    fn gte_requires_every_condition() {
        let state = json!({"tick": 4, "entropy": 0.2});
        assert!(matches_rule(&json!({"tick": {"op": "gte", "value": 3}}), &state));
        assert!(!matches_rule(&json!({"tick": {"op": "gte", "value": 9}, "entropy": 0.2}), &state));
    }
}

async fn universe_exists(id: i64) -> laravel::Result<bool> {
    let row = db::query!("SELECT id FROM universes WHERE id = {id}")
        .select_one_as::<IdRow>()
        .await?;
    Ok(row.is_some())
}
