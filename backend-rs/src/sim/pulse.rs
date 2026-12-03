//! Nhịp `worldos:pulse` cho vũ trụ thuộc world `is_autonomic`.
//!
//! Không chạy WorldRegulator, MultiverseScheduler hay EvolutionarySpark. Ba việc đó
//! vẫn nằm trong PHP cho đến khi module tương ứng chuyển sang.
//!
//! Bảng `jobs` của Laravel PHP chứa payload serialize của PHP. Worker Rust không đọc
//! được payload đó. PHP worker phải chạy đến khi `jobs` trống. Mỗi nhịp chỉ đếm và ghi log.

use laravel::db::{self, FromRow};

use crate::sim::tick::advance_universe;

#[derive(FromRow)]
struct IdRow {
    id: i64,
}

#[derive(FromRow)]
struct CountRow {
    n: i64,
}

pub async fn legacy_database_jobs() -> laravel::Result<i64> {
    let row = db::query!("SELECT COUNT(*)::bigint AS n FROM jobs")
        .select_one_as::<CountRow>()
        .await?;
    Ok(row.map(|row| row.n).unwrap_or(0))
}

pub async fn pulse_autonomic(ticks: i64) -> laravel::Result<Vec<(i64, String)>> {
    match legacy_database_jobs().await {
        Ok(count) if count > 0 => tracing::warn!(
            count,
            "PHP database queue still has jobs; the PHP worker must drain them. Rust does not execute serialized PHP payloads."
        ),
        Ok(_) => {}
        Err(error) => tracing::info!(%error, "legacy jobs table was not counted"),
    }

    let rows = db::query!(
        "SELECT u.id
         FROM universes u
         JOIN worlds w ON w.id = u.world_id
         WHERE w.is_autonomic IS TRUE AND u.status = 'active'
         ORDER BY u.id"
    )
    .select_as::<IdRow>()
    .await?;

    let mut results = Vec::with_capacity(rows.len());
    for row in rows {
        let outcome = advance_universe(row.id, ticks).await?;
        let status = if outcome.ok {
            "success".to_string()
        } else {
            format!("failed: {}", outcome.error_message.unwrap_or_else(|| "unknown".into()))
        };
        results.push((row.id, status));
    }
    Ok(results)
}

pub async fn scheduled_pulse() -> laravel::Result<()> {
    let _ = pulse_autonomic(1).await?;
    Ok(())
}
