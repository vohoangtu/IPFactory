use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::auth;
use crate::sim::social::{self, SocialConfig};

#[laravel::input]
#[validate(anyone)]
pub struct CascadeBody {
    #[validate(required)]
    universe_id: i64,
    model: Option<String>,
    topic: Option<String>,
    epsilon: Option<f64>,
    probability: Option<f64>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PostBody {
    #[validate(required)]
    universe_id: i64,
    #[validate(required)]
    actor_id: i64,
    topic: Option<String>,
    brief: Option<String>,
}

pub async fn cascade(input: ValidRequest<CascadeBody>) -> laravel::Result<Json<Value>> {
    let header = input.request().header("authorization").unwrap_or("");
    if auth::authorize(header, "simulation:advance").await?.is_none() {
        return Err(laravel::abort(401));
    }
    let config = SocialConfig {
        model: input.model.clone().unwrap_or_else(|| "degroot".into()),
        topic: input.topic.clone().unwrap_or_else(|| "stance".into()),
        epsilon: input.epsilon.unwrap_or(0.2),
        probability: input.probability.unwrap_or(0.5),
    };
    let body = social::run_now(input.universe_id, &config).await?;
    Ok(Json(json!({"data": body})))
}

pub async fn opinions(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(social::opinion_state(id).await?))
}

pub async fn enqueue(input: ValidRequest<PostBody>) -> laravel::Result<Response> {
    let header = input.request().header("authorization").unwrap_or("");
    if auth::authorize(header, "simulation:advance").await?.is_none() {
        return Err(laravel::abort(401));
    }
    let topic = input.topic.clone().unwrap_or_else(|| "stance".into());
    let brief = input.brief.clone().unwrap_or_default();
    let id = social::enqueue_post(input.universe_id, input.actor_id, &topic, &brief).await?;
    Ok(Json(json!({"data": {"id": id, "status": "queued"}}))
        .into_response()
        .with_status(StatusCode::ACCEPTED))
}
