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

async fn universe_exists(id: i64) -> laravel::Result<bool> {
    let row = db::query!("SELECT id FROM universes WHERE id = {id}")
        .select_one_as::<IdRow>()
        .await?;
    Ok(row.is_some())
}
