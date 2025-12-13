use crate::service::*;
use crate::state::ArcState;
use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::CookieJar;
use lib::errors::ServiceError;
use lib::jwt_util::*;
use openidconnect::{
    AuthorizationCode, CsrfToken, Nonce, PkceCodeChallenge, PkceCodeVerifier, Scope, TokenResponse,
    core::CoreAuthenticationFlow, reqwest::async_http_client,
};
use tracing::info;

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
            SHORT_LIVED_SECONDS,
        ))
        .add(build_cookie(
            OIDC_STATE_COOKIE,
            csrf_token.secret(),
            SHORT_LIVED_SECONDS,
        ))
        .add(build_cookie(
            OIDC_NONCE_COOKIE,
            nonce.secret(),
            SHORT_LIVED_SECONDS,
        ));

    info!("[LOGIN] Cookies set for PKCE, STATE, NONCE");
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
    let state_cookie = j
        .get(OIDC_STATE_COOKIE)
        .ok_or(ServiceError::PermissionDenied)?;
    let pkce_cookie = j
        .get(OIDC_PKCE_COOKIE)
        .ok_or(ServiceError::PermissionDenied)?;
    let nonce_cookie = j
        .get(OIDC_NONCE_COOKIE)
        .ok_or(ServiceError::PermissionDenied)?;

    if q.state != state_cookie.value() {
        return Err(ServiceError::PermissionDenied);
    }

    info!("[CALLBACK] Exchanging authorization code for token");
    let token = s
        .oidc_client
        .exchange_code(AuthorizationCode::new(q.code))
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_cookie.value().to_string()))
        .request_async(async_http_client)
        .await
        .map_err(|_| ServiceError::BadRequest("exchange code fail".to_string()))?;
    info!("[CALLBACK] Token exchange succeeded");

    let id_token = token
        .id_token()
        .ok_or(ServiceError::NotFound("missing id token".into()))?;

    let id_claims = id_token
        .claims(
            &s.oidc_client.id_token_verifier(),
            &Nonce::new(nonce_cookie.value().into()),
        )
        .map_err(|_| ServiceError::Unknown)?;
    // check issuer, exp token

    let sub = id_claims.subject();
    let email = id_claims
        .email()
        .ok_or(ServiceError::NotFound("missing email".into()))?;
    let name = id_claims
        .name()
        .and_then(|n| n.get(None))
        .ok_or(ServiceError::NotFound("missing name".into()))?;

    // let claims = create_or_get(&s, sub, email, name, LONG_LIVED_SECONDS).await?;

    let claims = Claims::new(
        sub.to_string(),
        name.to_string(),
        email.to_string(),
        LONG_LIVED_SECONDS,
    );
    let jwt = generate_jwt(&s.private_key, claims).map_err(ServiceError::from)?;

    let jar = j
        .remove(clear_cookie(OIDC_STATE_COOKIE))
        .remove(clear_cookie(OIDC_PKCE_COOKIE))
        .remove(clear_cookie(OIDC_NONCE_COOKIE))
        .add(build_cookie(APP_JWT_COOKIE, &jwt, LONG_LIVED_SECONDS));

    info!("[CALLBACK] Cookies updated, redirecting to client");
    Ok((jar, Redirect::to(&s.c.client_redirect_url)))
}

pub async fn h_logout(j: CookieJar) -> impl IntoResponse {
    info!("[LOGOUT] Clearing JWT cookie");
    j.remove(clear_cookie(APP_JWT_COOKIE))
}

pub async fn h_public_key(State(s): State<ArcState>) -> impl IntoResponse {
    info!("[PUBLIC_KEY] Serving public key");
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/plain"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=1800"), //cache 30min
        ],
        s.public_key.clone(),
    )
}
