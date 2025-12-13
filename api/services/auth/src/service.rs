use crate::state::ArcState;
use axum_extra::extract::cookie::Cookie;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use lib::errors::{InfraError, ServiceError};
use lib::jwt_util::Claims;
use lib::proto::user::v1::{CreateReq, GetReq};
use tonic::Request;

pub fn generate_jwt(private_key: &Vec<u8>, c: Claims) -> Result<String, InfraError> {
    let header = Header::new(Algorithm::RS256);
    let key = EncodingKey::from_rsa_pem(private_key)?;

    Ok(encode(&header, &c, &key)?)
}

pub fn build_cookie(name: &str, value: &str, age_secs: i64) -> Cookie<'static> {
    Cookie::build((name.to_owned(), value.to_owned()))
        .path("/")
        .secure(false) // dev only
        .same_site(axum_extra::extract::cookie::SameSite::None) // dev only
        .http_only(true)
        .max_age(time::Duration::seconds(age_secs))
        .build()
}

pub fn clear_cookie(name: &str) -> Cookie<'static> {
    build_cookie(name, "", 0)
}

pub async fn create_or_get(
    s: &ArcState,
    sub: &str,
    email: &str,
    name: &str,
    age_secs: i64,
) -> Result<Claims, ServiceError> {
    let get_req = GetReq {
        id: None,
        sub: sub.to_string(),
    };

    let u = match s.user_grpc.clone().get(Request::new(get_req)).await {
        Ok(resp) => resp.into_inner(),
        Err(_) => {
            let create_req = CreateReq {
                sub: sub.to_string(),
                email: email.to_string(),
                name: name.to_string(),
            };
            let resp = s
                .user_grpc
                .clone()
                .create(Request::new(create_req))
                .await
                .map_err(ServiceError::from)?;

            resp.into_inner()
        }
    };

    Ok(Claims::new(u.sub, u.name, u.email, age_secs))
}
