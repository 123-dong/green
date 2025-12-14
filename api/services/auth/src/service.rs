use crate::state::ArcState;
use axum_extra::extract::cookie::Cookie;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use lib::errors::{InfraError, ServiceError};
use lib::jwt_util::Claims;
use lib::proto::user::v1::{CreateReq, GetReq};
use tracing::info;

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
    let mut client = s.user_grpc.clone();
    let get_req = GetReq {
        id: None,
        sub: sub.to_string(),
    };
    match client.get(get_req).await {
        Ok(r) => {
            let u = r.into_inner();
            info!("[GET] {}", u.email);
            Ok(Claims::new(u.sub, u.email, u.name, age_secs))
        }
        Err(status) => {
            if status.code() == tonic::Code::NotFound {
                let create_req = CreateReq {
                    sub: sub.to_string(),
                    email: email.to_string(),
                    name: name.to_string(),
                };
                let r = client
                    .create(create_req)
                    .await
                    .map_err(|_| ServiceError::Unknown)?;
                let u = r.into_inner();
                info!("[CREATE] {}", u.email);
                Ok(Claims::new(sub.to_string(), u.name, u.email, age_secs))
            } else {
                Err(ServiceError::Unknown)
            }
        }
    }
}
