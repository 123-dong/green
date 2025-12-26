use crate::service::FeedService;
use crate::state::ArcState;
use axum::{
    Json,
    extract::{Extension, State},
    http::{Response, StatusCode},
    response::IntoResponse,
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use lib::errors::ServiceError;
use lib::jwt_util::{APP_JWT_COOKIE, AppClaims, verify_jwt};
use tracing::{error, info};

#[derive(serde::Serialize)]
pub struct UserInfoRes {
    pub nickname: String,
    pub avatar: String,
}

fn build_cookie(name: &str, value: &str, age_secs: i64) -> Cookie<'static> {
    Cookie::build((name.to_owned(), value.to_owned()))
        .path("/")
        .secure(false) // dev only
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .http_only(true)
        .max_age(time::Duration::seconds(age_secs))
        .build()
}

pub async fn h_me(Extension(c): Extension<AppClaims>) -> impl IntoResponse {
    Json(UserInfoRes {
        nickname: c.nickname.unwrap_or_default(),
        avatar: c.avatar.unwrap_or_default(),
    })
}

pub async fn h_jwt_middleware(
    State(s): State<ArcState>,
    mut req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, ServiceError> {
    let jar = CookieJar::from_headers(req.headers());

    let token = jar
        .get(APP_JWT_COOKIE)
        .ok_or(ServiceError::Forbidden)?
        .value();

    let claims = verify_jwt(&s.jwt_pk, token).map_err(|e| {
        error!("JWT Verification failed: {:?}", e);
        ServiceError::Forbidden
    })?;

    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

pub async fn h_login_proxy(State(s): State<ArcState>) -> Result<impl IntoResponse, ServiceError> {
    let url = format!("{}/auth/login", s.c.auth_addr);

    let resp = s.http.get(&url).send().await.map_err(|e| {
        error!("Login proxy error: {}", e);
        ServiceError::Infra(e.into())
    })?;

    let status = resp.status();
    let headers = resp.headers().clone();
    let body = resp.bytes().await.map_err(|e| {
        error!("Failed to read proxy body: {}", e);
        ServiceError::Infra(e.into())
    })?;

    let mut response = Response::builder().status(status);
    if let Some(h) = response.headers_mut() {
        *h = headers;
    }

    info!("[PROXY] Login request forwarded");
    Ok(response.body(axum::body::Body::from(body)).unwrap())
}

pub async fn h_logout(j: CookieJar) -> impl IntoResponse {
    let cookie = Cookie::build((APP_JWT_COOKIE, ""))
        .path("/")
        .max_age(time::Duration::ZERO)
        .build();
    (StatusCode::NO_CONTENT, j.add(cookie))
}

pub async fn h_feed(
    State(s): State<ArcState>,
    Extension(c): Extension<AppClaims>,
) -> Result<impl IntoResponse, ServiceError> {
    info!("[Request] Fetching feed for: {}", c.email);
    let payload = FeedService::init_feed(&s, &c.id).await?;
    Ok(Json(payload))
}
