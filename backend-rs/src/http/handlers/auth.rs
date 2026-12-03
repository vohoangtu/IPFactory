use laravel::axum::http::HeaderMap;
use laravel::prelude::*;
use serde_json::{json, Value};

use crate::auth::{self, PublicUser};
use crate::throttle;

fn client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("local")
        .split(',')
        .next()
        .unwrap_or("local")
        .trim()
        .to_string()
}

fn too_many() -> Response {
    Json(json!({ "message": "Quá nhiều lần thử. Hãy đợi một phút." }))
        .into_response()
        .with_status(StatusCode::TOO_MANY_REQUESTS)
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginBody {
    #[validate(required)]
    email: String,
    #[validate(required)]
    password: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterBody {
    #[validate(required)]
    name: String,
    #[validate(required)]
    email: String,
    #[validate(required)]
    password: String,
    password_confirmation: Option<String>,
}

fn user_json(user: &PublicUser) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
    })
}

fn token_json(user: &PublicUser, token: &str) -> Value {
    json!({
        "access_token": token,
        "token_type": "Bearer",
        "user": user_json(user),
    })
}

pub async fn login(headers: HeaderMap, Valid(body): Valid<LoginBody>) -> laravel::Result<Response> {
    if !throttle::allow(&throttle::key(body.email.trim(), &client_ip(&headers)), std::time::Instant::now()) {
        return Ok(too_many());
    }
    match auth::login(body.email.trim(), &body.password).await? {
        Some((user, token)) => Ok(Json(token_json(&user, &token)).into_response()),
        None => Ok(Json(json!({
            "message": "Email hoặc mật khẩu không đúng.",
            "errors": { "email": ["Email hoặc mật khẩu không đúng."] }
        }))
        .into_response()
        .with_status(StatusCode::UNAUTHORIZED)),
    }
}

pub async fn register(headers: HeaderMap, Valid(body): Valid<RegisterBody>) -> laravel::Result<Response> {
    if !throttle::allow(&throttle::key(body.email.trim(), &client_ip(&headers)), std::time::Instant::now()) {
        return Ok(too_many());
    }
    if body
        .password_confirmation
        .as_deref()
        .is_some_and(|confirm| confirm != body.password)
    {
        return Ok(Json(json!({
            "message": "Xác nhận mật khẩu không khớp.",
            "errors": { "password": ["Xác nhận mật khẩu không khớp."] }
        }))
        .into_response()
        .with_status(StatusCode::UNPROCESSABLE_ENTITY));
    }
    match auth::register(body.name.trim(), body.email.trim(), &body.password).await? {
        Ok((user, token)) => Ok(Json(token_json(&user, &token))
            .into_response()
            .with_status(StatusCode::CREATED)),
        Err(message) => Ok(Json(json!({
            "message": message,
            "errors": { "email": [message] }
        }))
        .into_response()
        .with_status(StatusCode::UNPROCESSABLE_ENTITY)),
    }
}

pub async fn logout(request: Request) -> laravel::Result<Json<Value>> {
    let header = request.header("authorization").unwrap_or("");
    if auth::authorize(header, "*").await?.is_none() {
        return Err(laravel::abort(401));
    }
    auth::revoke(header).await?;
    Ok(Json(json!({ "message": "Đã đăng xuất" })))
}

pub async fn me(request: Request) -> laravel::Result<Json<Value>> {
    let header = request.header("authorization").unwrap_or("");
    let Some(principal) = auth::authorize(header, "*").await? else {
        return Err(laravel::abort(401));
    };
    let Some(user) = auth::user_by_id(principal.user_id).await? else {
        return Err(laravel::abort(401));
    };
    Ok(Json(user_json(&user)))
}
