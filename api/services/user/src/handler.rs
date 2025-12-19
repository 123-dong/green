use crate::service::ArcService;
use tonic::{Response, Status};

pub struct AppGrpc {
    pub s: ArcService,
}

impl AppGrpc {
    pub fn new(s: ArcService) -> Self {
        Self { s }
    }
}

#[tonic::async_trait]
impl lib::proto::user::v1::user_service_server::UserService for AppGrpc {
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
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> Result<Response<lib::proto::user::v1::Empty>, Status> {
        let req = request.into_inner();
        self.s.delete_user(&req.id).await?;
        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }

    async fn set_follow(
        &self,
        request: tonic::Request<lib::proto::user::v1::FollowReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::Empty>, tonic::Status> {
        let r = request.into_inner();
        self.s.set_follow(&r.src_id, &r.target_id, r.set).await?;
        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }

    async fn list_follow(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::ListFollowRes>, tonic::Status>
    {
        let body = request.into_inner();
        let ids = self.s.list_follow(&body.id).await?;
        Ok(Response::new(lib::proto::user::v1::ListFollowRes { ids }))
    }
}
