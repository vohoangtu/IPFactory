use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::Value;

use crate::auth;
use crate::jwt;
use crate::realtime::{channel_allowed, subscribe_response};

#[laravel::input]
#[validate(anyone)]
pub struct SubscribeBody {
    #[validate(required)]
    channel: String,
}

/// Centrifugo subscribe proxy. Chưa được bật trong `config.json` (`client.insecure`
/// vẫn true) cho đến khi có stack đang chạy để kiểm kết nối.
pub async fn token(headers: laravel::axum::http::HeaderMap) -> laravel::Result<Response> {
    let secret = std::env::var("CENTRIFUGO_SECRET").unwrap_or_default();
    if secret.is_empty() {
        return Ok(Json(serde_json::json!({"error": "Centrifugo not configured"}))
            .into_response()
            .with_status(StatusCode::SERVICE_UNAVAILABLE));
    }
    let header = headers.get("authorization").and_then(|value| value.to_str().ok()).unwrap_or("");
    let sub = if let Some(principal) = auth::authenticate(header).await? {
        principal.user_id.to_string()
    } else {
        let digest = crate::auth::sha256_hex(header);
        format!("anonymous-{}", &digest[..8])
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    Ok(Json(serde_json::json!({"token": jwt::connection_token(&sub, &secret, now, 86_400)})).into_response())
}

pub async fn subscribe(Valid(body): Valid<SubscribeBody>) -> laravel::Result<Json<Value>> {
    let allowed = if let Some(id) = universe_id(&body.channel) {
        let id_u = id as u64;
        channel_allowed(&body.channel, |want| want == id_u) && universe_is_open(id).await?
    } else {
        channel_allowed(&body.channel, |_| false)
    };
    Ok(Json(subscribe_response(allowed)))
}

fn universe_id(channel: &str) -> Option<i64> {
    let rest = channel.strip_prefix("universes:")?;
    rest.split(':').next()?.parse().ok()
}

async fn universe_is_open(id: i64) -> laravel::Result<bool> {
    use laravel::db::{self, FromRow};
    #[derive(FromRow)]
    struct Row {
        present: bool,
    }
    let row = db::query!(
        "SELECT EXISTS(
            SELECT 1 FROM universes WHERE id = {id} AND status IN ('active', 'paused')
         ) AS present"
    )
    .select_one_as::<Row>()
    .await?;
    Ok(row.is_some_and(|row| row.present))
}
