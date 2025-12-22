use crate::state::ArcState;
use axum::extract::{Extension, State};
use axum::{Json, http::StatusCode, response::IntoResponse};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use lib::errors::ServiceError;
use lib::jwt_util::{APP_JWT_COOKIE, AppClaims, verify_jwt};
use tracing::info;

fn build_cookie(name: &str, value: &str, age_secs: i64) -> Cookie<'static> {
    Cookie::build((name.to_owned(), value.to_owned()))
        .path("/")
        .secure(false) // dev only
        .same_site(axum_extra::extract::cookie::SameSite::None) // dev only
        .http_only(true)
        .max_age(time::Duration::seconds(age_secs))
        .build()
}
fn clear_cookie(name: &str) -> Cookie<'static> {
    build_cookie(name, "", 0)
}

pub async fn h_me(Extension(c): Extension<AppClaims>) -> impl IntoResponse {
    #[derive(serde::Serialize)]
    struct UserInfo {
        name: String,
        email: String,
    }
    Json(UserInfo {
        name: c.name,
        email: c.email,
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

pub async fn h_feed(
    State(s): State<ArcState>,
    Extension(c): Extension<AppClaims>,
) -> Result<impl IntoResponse, ServiceError> {
    info!("[debug] list post from {}", c.email);
    let req = lib::proto::post::v1::ListReq { user_id: c.id };

    let post = s
        .post_grpc
        .clone()
        .list(req)
        .await
        .map_err(|e| {
            tracing::error!("post_grpc.list error: {e}");
            ServiceError::Unknown
        })?
        .into_inner();

    Ok(Json(post))
}
