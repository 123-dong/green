use crate::{service::*, state::ArcState};
use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use lib::{
    errors::{InfraError, ServiceError},
    jwt_util::{APP_JWT_COOKIE, generate_jwt},
};
use openidconnect::{
    AccessTokenHash, AuthorizationCode, CsrfToken, Nonce, OAuth2TokenResponse, PkceCodeChallenge,
    PkceCodeVerifier, Scope, TokenResponse, core::CoreAuthenticationFlow,
    reqwest::async_http_client,
};
use tracing::info;

const LONG_LIVED_SECS: i64 = 1800;
const SHORT_LIVED_SECS: i64 = 300;
const OIDC_PKCE_COOKIE: &str = "oidc_pkce";
const OIDC_STATE_COOKIE: &str = "oidc_state";
const OIDC_NONCE_COOKIE: &str = "oidc_nonce";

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

pub async fn h_login(
    State(s): State<ArcState>,
    j: CookieJar,
) -> Result<impl IntoResponse, ServiceError> {
    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    let (auth_url, csrf_token, nonce) = s
        .oidc_client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("openid".into()))
        .add_scope(Scope::new("email".into()))
        .add_scope(Scope::new("profile".into()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    let jar = j
        .add(build_cookie(
            OIDC_PKCE_COOKIE,
            pkce_verifier.secret(),
            SHORT_LIVED_SECS,
        ))
        .add(build_cookie(
            OIDC_STATE_COOKIE,
            csrf_token.secret(),
            SHORT_LIVED_SECS,
        ))
        .add(build_cookie(
            OIDC_NONCE_COOKIE,
            nonce.secret(),
            SHORT_LIVED_SECS,
        ));
    Ok((jar, Redirect::temporary(auth_url.as_str())))
}

#[derive(serde::Deserialize)]
pub struct CallbackQuery {
    code: String,
    state: String,
}

pub async fn h_callback(
    j: CookieJar,
    Query(q): Query<CallbackQuery>,
    State(s): State<ArcState>,
) -> Result<impl IntoResponse, ServiceError> {
    let state_cookie = j.get(OIDC_STATE_COOKIE).ok_or(ServiceError::Forbidden)?;
    let pkce_cookie = j.get(OIDC_PKCE_COOKIE).ok_or(ServiceError::Forbidden)?;
    let nonce_cookie = j.get(OIDC_NONCE_COOKIE).ok_or(ServiceError::Forbidden)?;

    if q.state != state_cookie.value() {
        return Err(ServiceError::Forbidden);
    }

    let token_response = s
        .oidc_client
        .exchange_code(AuthorizationCode::new(q.code))
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_cookie.value().into()))
        .request_async(async_http_client)
        .await
        .map_err(|e| ServiceError::BadRequest(format!("token exchange fail: {e}")))?;

    let id_token = token_response
        .id_token()
        .ok_or_else(|| ServiceError::NotFound("missing id token".into()))?;
    let claims = id_token
        .claims(
            &s.oidc_client.id_token_verifier(),
            &Nonce::new(nonce_cookie.value().into()),
        )
        .map_err(|e| InfraError::Other(format!("claims exchange fail: {e}")))?;

    if let Some(expected_access_token_hash) = claims.access_token_hash() {
        let actual_access_token_hash = AccessTokenHash::from_token(
            token_response.access_token(),
            &id_token.signing_alg().map_err(|_| ServiceError::Unknown)?,
        )
        .map_err(|_| ServiceError::Unknown)?;
        if actual_access_token_hash != *expected_access_token_hash {
            return Err(ServiceError::BadRequest("invalid access token".into()));
        }
    }

    // let email_verify = claims.email_verified();
    // info!("[debug] {:?}", email_verify);

    if !claims.email_verified().unwrap_or(false) {
        return Err(ServiceError::Forbidden);
    }

    let sub = claims.subject();
    let email = claims
        .email()
        .ok_or_else(|| ServiceError::NotFound("missing email".into()))?;

    // let name = claims
    //     .name()
    //     .and_then(|n| n.get(None))
    //     .ok_or_else(|| ServiceError::NotFound("missing name".into()))?;

    // let userinfo: CoreUserInfoClaims = s
    //     .oidc_client
    //     .user_info(token_response.access_token().to_owned(), None)
    //     .map_err(|_| ServiceError::NotFound("no user info endpoint".into()))?
    //     .request_async(async_http_client)
    //     .await
    //     .map_err(|_| ServiceError::BadRequest("Failed requesting user info".into()))?;

    let app_claims = create_app_claims(&s, &sub, &email, LONG_LIVED_SECS).await?;
    let app_jwt = generate_jwt(&s.c.private_pem, app_claims).map_err(ServiceError::from)?;

    let jar = j
        .remove(clear_cookie(OIDC_STATE_COOKIE))
        .remove(clear_cookie(OIDC_PKCE_COOKIE))
        .remove(clear_cookie(OIDC_NONCE_COOKIE))
        .add(build_cookie(APP_JWT_COOKIE, &app_jwt, LONG_LIVED_SECS));

    Ok((jar, Redirect::to(&s.c.client_redirect_url)))
}

pub async fn h_clear_cookie(j: CookieJar) -> impl IntoResponse {
    info!("[debug] clear cookie");
    j.remove(clear_cookie(APP_JWT_COOKIE))
}

pub async fn h_public_key(State(s): State<ArcState>) -> impl IntoResponse {
    info!("[debug] pk called");
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/plain"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=1800"),
        ],
        s.c.public_pem.clone(),
    )
}
