use crate::repo::UserDb;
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

impl From<UserDb> for lib::proto::user::v1::User {
    fn from(u: UserDb) -> Self {
        Self {
            id: u.id.into(),
            sub: u.sub.unwrap_or_default(),
            email: u.email,
            name: u.name.unwrap_or_default(),
            created_at: u.created_at.to_string(),
        }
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
        Ok(Response::new(u.into()))
    }

    async fn get_bulk(
        &self,
        request: tonic::Request<lib::proto::user::v1::GetBulkReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::GetBulkRes>, tonic::Status> {
        let req = request.into_inner();
        let u = self.s.get_bulk_user(&req.ids).await?;
        let users = u.into_iter().map(Into::into).collect();
        Ok(Response::new(lib::proto::user::v1::GetBulkRes { users }))
    }

    async fn get_id(
        &self,
        request: tonic::Request<lib::proto::user::v1::GetIdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::User>, tonic::Status> {
        let id = request.into_inner().id;
        let u = self.s.find_id_user(&id).await?;
        Ok(Response::new(u.into()))
    }

    async fn get_sub(
        &self,
        request: tonic::Request<lib::proto::user::v1::GetSubReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::User>, tonic::Status> {
        let sub = request.into_inner().sub;
        let u = self.s.find_sub_user(&sub).await?;
        Ok(Response::new(u.into()))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::user::v1::GetIdReq>,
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
