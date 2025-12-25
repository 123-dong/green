use crate::state::ArcState;
use lib::errors::ServiceError;
use lib::jwt_util::AppClaims;
use lib::proto::user::v1::{CreateReq, IdReq};
use tracing::info;

pub async fn create_app_claims(
    s: &ArcState,
    sub: &str,
    email: &str,
    exp_secs: i64,
) -> Result<AppClaims, ServiceError> {
    let mut client = s.user_grpc.clone();
    let sub_req = IdReq { id: sub.into() };

    match client.get(sub_req).await {
        Ok(r) => {
            let u = r.into_inner();
            info!("[GET] {}", u.email);
            Ok(AppClaims::new(
                &u.id,
                &u.sub,
                &u.email,
                Some(&u.nickname),
                Some(&u.avatar),
                exp_secs,
            ))
        }
        Err(status) if status.code() == tonic::Code::NotFound => {
            let create_req = CreateReq {
                sub: sub.into(),
                email: email.into(),
            };

            let r = client
                .create(create_req)
                .await
                .map_err(|e| ServiceError::BadRequest(format!("create fail: {e}")))?;

            let u = r.into_inner();
            info!("[CREATE] {}", u.email);
            Ok(AppClaims::new(
                &u.id,
                &u.sub,
                &u.email,
                Some(&u.nickname),
                Some(&u.avatar),
                exp_secs,
            ))
        }
        Err(e) => Err(ServiceError::BadRequest(format!("get user fail: {e}"))),
    }
}
