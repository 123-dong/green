use crate::service::{ArcFollowSvc, ArcUserSvc};
use tonic::{Response, Status};

pub struct UserGrpc {
    pub s: ArcUserSvc,
}
impl UserGrpc {
    pub fn new(s: ArcUserSvc) -> Self {
        Self { s }
    }
}
#[tonic::async_trait]
impl lib::proto::user::v1::user_service_server::UserService for UserGrpc {
    async fn create(
        &self,
        request: tonic::Request<lib::proto::user::v1::CreateReq>,
    ) -> Result<Response<lib::proto::user::v1::User>, Status> {
        let body = request.into_inner();
        let u = self
            .s
            .create_user(&body.sub, &body.email, &body.name)
            .await?;
        Ok(Response::new(u))
    }

    async fn get(
        &self,
        request: tonic::Request<lib::proto::user::v1::GetReq>,
    ) -> Result<Response<lib::proto::user::v1::User>, Status> {
        let req = request.into_inner();
        let u = self.s.get_user(&req.sub).await?;
        Ok(Response::new(u))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::user::v1::DeleteReq>,
    ) -> Result<Response<lib::proto::user::v1::Empty>, Status> {
        let req = request.into_inner();
        self.s.delete_user(&req.id).await?;
        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }
}

pub struct FollowGrpc {
    pub s: ArcFollowSvc,
}
impl FollowGrpc {
    pub fn new(s: ArcFollowSvc) -> Self {
        Self { s }
    }
}
#[tonic::async_trait]
impl lib::proto::follow::v1::follow_service_server::FollowService for FollowGrpc {
    async fn set(
        &self,
        request: tonic::Request<lib::proto::follow::v1::SetReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::follow::v1::Empty>, tonic::Status> {
        let req = request.into_inner();
        self.s
            .set_follow(&req.src_id, &req.target_id, req.follow)
            .await?;
        Ok(Response::new(lib::proto::follow::v1::Empty {}))
    }

    async fn list(
        &self,
        request: tonic::Request<lib::proto::follow::v1::ListReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::follow::v1::ListRes>, tonic::Status> {
        let req = request.into_inner();
        let target_ids = self.s.list_follow(&req.src_id).await?;
        Ok(Response::new(lib::proto::follow::v1::ListRes {
            target_ids,
        }))
    }
}
