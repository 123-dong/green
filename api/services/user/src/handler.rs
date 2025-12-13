use crate::service::AppService;
use tonic::{Response, Status};
use uuid::Uuid;

pub struct AppGrpc {
    pub s: AppService,
}

impl AppGrpc {
    pub fn new(s: AppService) -> Self {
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
        let id = request
            .into_inner()
            .id
            .ok_or_else(|| Status::not_found("user not found"))?;
        let u = self.s.get_user_sub(&id).await?;
        Ok(Response::new(u))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> Result<Response<lib::proto::user::v1::Empty>, Status> {
        let body = request.into_inner();
        let uuid = Uuid::parse_str(&body.id)
            .map_err(|_| Status::invalid_argument("invalid uuid format"))?;

        self.s.delete_user(uuid).await?;

        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }

    async fn set_follow(
        &self,
        request: tonic::Request<lib::proto::user::v1::FollowReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::Empty>, tonic::Status> {
        let r = request.into_inner();

        self.s
            .set_follow(&r.follower_id, &r.followee_id, r.state)
            .await
            .map_err(|_| Status::invalid_argument("invalid uuid format"))?;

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
