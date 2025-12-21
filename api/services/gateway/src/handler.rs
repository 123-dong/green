use crate::service::clear_cookie;
use crate::state::ArcState;
use axum::extract::{Extension, State};
use axum::{Json, http::StatusCode, response::IntoResponse};
use axum_extra::extract::CookieJar;
use lib::errors::ServiceError;
use lib::jwt_util::{APP_JWT_COOKIE, Claims, verify_jwt};
use tracing::info;

pub async fn h_profile(Extension(c): Extension<Claims>) -> impl IntoResponse {
    Json(Claims {
        sub: c.sub,
        email: c.email,
        name: c.name,
        exp: c.exp,
    })
}

pub async fn h_jwt_middleware(
    State(s): State<ArcState>,
    mut r: axum::http::Request<axum::body::Body>,
    n: axum::middleware::Next,
) -> Result<axum::response::Response, ServiceError> {
    let j = CookieJar::from_headers(r.headers());
    let token = j.get(APP_JWT_COOKIE).ok_or(ServiceError::Forbidden)?;
    let claims = verify_jwt(&s.jwt_pk, token.value()).map_err(|_| ServiceError::Forbidden)?;
    r.extensions_mut().insert(claims);
    Ok(n.run(r).await)
}

pub async fn h_login_proxy(State(s): State<ArcState>) -> Result<impl IntoResponse, ServiceError> {
    let url = format!("{}/auth/login", s.c.auth_addr);
    // info!("[debug] {}", url);
    let resp = s
        .http_client
        .get(&url)
        .send()
        .await
        .map_err(|_| ServiceError::Unknown)?;

    let status = resp.status();
    let headers = resp.headers().clone();
    let body = resp.bytes().await.map_err(|_| ServiceError::Unknown)?;

    let mut response = axum::http::Response::builder().status(status);
    *response.headers_mut().unwrap() = headers;
    info!("[LOGIN]");
    Ok(response.body(axum::body::Body::from(body)).unwrap())
}

pub async fn h_logout(j: CookieJar) -> impl IntoResponse {
    // info!("[LOGOUT]");
    let j = j.remove(clear_cookie(APP_JWT_COOKIE));
    (StatusCode::NO_CONTENT, j)
}

// pub async fn h_feed(State(s): State<ArcState>) -> impl IntoResponse {
//   let feed = s.post_grpc.list(request)
// }
