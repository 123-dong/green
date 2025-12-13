use crate::state::ArcState;
use axum::Json;
use axum::extract::{Extension, State};
use axum::response::IntoResponse;
use axum_extra::extract::CookieJar;
use lib::errors::ServiceError;
use lib::jwt_util::{APP_JWT_COOKIE, Claims, verify_jwt};
use tracing::info;

pub async fn h_profile(Extension(c): Extension<Claims>) -> impl IntoResponse {
    info!("start profile");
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
    let token = j
        .get(APP_JWT_COOKIE)
        .ok_or(ServiceError::PermissionDenied)?;

    let claims =
        verify_jwt(&s.jwt_pk, token.value()).map_err(|_| ServiceError::PermissionDenied)?;

    r.extensions_mut().insert(claims);
    Ok(n.run(r).await)
}

pub async fn h_login_proxy(State(s): State<ArcState>) -> Result<impl IntoResponse, ServiceError> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| ServiceError::Unknown)?;

    let url = format!("{}/auth/login", s.c.auth_addr);
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|_| ServiceError::Unknown)?;

    let mut out_headers = axum::http::HeaderMap::new();
    for (k, v) in resp.headers().iter() {
        out_headers.insert(k, v.clone());
    }

    Ok((resp.status(), out_headers))
}
