use crate::state::ArcState;
use lib::errors::ServiceError;
use lib::jwt_util::AppClaims;
use lib::proto::user::v1::{CreateReq, GetReq};
use tracing::info;

pub async fn create_app_claims(
    s: &ArcState,
    sub: &str,
    email: &str,
    name: &str,
    exp_secs: i64,
) -> Result<AppClaims, ServiceError> {
    let mut client = s.user_grpc.clone();

    let get_req = GetReq {
        id: None,
        sub: sub.into(),
    };

    match client.get(get_req).await {
        Ok(r) => {
            let u = r.into_inner();
            info!("[GET] {}", u.email);
            Ok(AppClaims::new(&u.id, &u.sub, &u.name, &u.email, exp_secs))
        }
        Err(status) if status.code() == tonic::Code::NotFound => {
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
            Ok(AppClaims::new(&u.id, &u.sub, &u.name, &u.email, exp_secs))
        }
        Err(e) => Err(ServiceError::BadRequest(format!("get user fail: {e}"))),
    }
}
