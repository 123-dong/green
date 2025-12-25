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
    struct Info {
        nickname: String,
        avatar: String,
    }
    Json(Info {
        nickname: c.nickname.unwrap_or_default(),
        avatar: c.avatar.unwrap_or_default(),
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

#[derive(serde::Serialize)]
struct PostPayload {
    id: String,
    nickname: String,
    avatar: String,
    content: String,
    media_url: String,
    created_at: String,
}

impl PostPayload {
    fn new(
        id: &str,
        nickname: &str,
        avatar: &str,
        content: &str,
        media_url: &str,
        created_at: &str,
    ) -> Self {
        Self {
            id: id.into(),
            nickname: nickname.into(),
            avatar: avatar.into(),
            content: content.into(),
            media_url: media_url.into(),
            created_at: created_at.into(),
        }
    }
}

pub async fn h_feed(
    State(s): State<ArcState>,
    Extension(c): Extension<AppClaims>,
) -> Result<impl IntoResponse, ServiceError> {
    info!("[debug] list post from {}", c.email);

    let mut post_client = s.post_grpc.clone();
    let mut user_client = s.user_grpc.clone();

    // 1. Lấy posts
    let post_info = post_client
        .list(lib::proto::post::v1::ListReq {
            user_id: c.id.clone(),
        })
        .await
        .map_err(|e| {
            tracing::error!("post_grpc.list error: {e}");
            ServiceError::Unknown
        })?
        .into_inner();

    if post_info.posts.is_empty() {
        return Ok(Json(Vec::<PostPayload>::new()));
    }

    // 2. Gom author_id (unique)
    use std::collections::HashSet;
    let author_ids: Vec<String> = post_info
        .posts
        .iter()
        .map(|p| p.author_id.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    // 3. Gọi user GetBulk 1 lần
    let users_res = user_client
        .get_bulk(lib::proto::user::v1::IdsReq { ids: author_ids })
        .await
        .map_err(|e| {
            tracing::error!("user_grpc.get_bulk error: {e}");
            ServiceError::Unknown
        })?
        .into_inner();

    // 4. Build map user_id -> user
    use std::collections::HashMap;
    let user_map: HashMap<String, lib::proto::user::v1::UserRes> = users_res
        .users
        .into_iter()
        .map(|u| (u.id.clone(), u))
        .collect();

    // 5. Merge sang PostPayload
    let posts_payload: Vec<PostPayload> = post_info
        .posts
        .into_iter()
        .filter_map(|p| {
            let user = user_map.get(&p.author_id)?;
            Some(PostPayload::new(
                &p.id,
                &user.nickname,
                &user.avatar,
                &p.content,
                &p.media_url,
                &p.created_at,
            ))
        })
        .collect();

    Ok(Json(posts_payload))
}
