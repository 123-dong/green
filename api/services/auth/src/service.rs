use crate::state::ArcState;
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
        sub: sub.into(),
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
                    sub: sub.into(),
                    email: email.into(),
                    name: name.into(),
                };
                let r = client
                    .create(create_req)
                    .await
                    .map_err(|e| ServiceError::BadRequest(format!("create fail: {e}")))?;
                let u = r.into_inner();
                info!("[CREATE] {}", u.email);
                Ok(Claims::new(sub.into(), u.name, u.email, age_secs))
            } else {
                Err(ServiceError::Unknown)
            }
        }
    }
}
