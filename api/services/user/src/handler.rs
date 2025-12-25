use crate::repo::UserDb;
use crate::service::{ArcFollowS, ArcUserS};
use tonic::{Response, Status};

fn to_proto(db: UserDb) -> lib::proto::user::v1::UserRes {
    lib::proto::user::v1::UserRes {
        id: db.id.to_string(),
        sub: db.sub,
        email: db.email,
        nickname: db.nickname.unwrap_or_default(),
        avatar: db.avatar.unwrap_or_default(),
    }
}

pub struct UserGrpc {
    pub s: ArcUserS,
}
impl UserGrpc {
    pub fn new(s: ArcUserS) -> Self {
        Self { s }
    }
}
#[tonic::async_trait]
impl lib::proto::user::v1::user_server::User for UserGrpc {
    async fn create(
        &self,
        request: tonic::Request<lib::proto::user::v1::CreateReq>,
    ) -> Result<Response<lib::proto::user::v1::UserRes>, Status> {
        let body = request.into_inner();
        let u = self
            .s
            .create_user(&body.sub, &body.email)
            .await
            .map(to_proto)?;
        Ok(Response::new(u))
    }

    async fn get_bulk(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdsReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::UsersRes>, tonic::Status> {
        let req = request.into_inner();
        let u = self.s.get_bulk_user(&req.ids).await?;
        let users = u.into_iter().map(to_proto).collect();
        Ok(Response::new(lib::proto::user::v1::UsersRes {
            users,
            // count: 0,
        }))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> Result<Response<lib::proto::user::v1::Empty>, Status> {
        let req = request.into_inner();
        self.s.delete_user(&req.id).await?;
        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }

    async fn get(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::UserRes>, tonic::Status> {
        let req = request.into_inner();
        let u = self.s.find_user(&req.id).await.map(to_proto)?;
        Ok(Response::new(u))
    }

    async fn update(
        &self,
        request: tonic::Request<lib::proto::user::v1::UpdateReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::UserRes>, tonic::Status> {
        let req = request.into_inner();
        let u = self
            .s
            .update_user(&req.id, Some(&req.nickname), Some(&req.avatar))
            .await
            .map(to_proto)?;
        Ok(Response::new(u))
    }
}

pub struct FollowGrpc {
    pub s: ArcFollowS,
}
impl FollowGrpc {
    pub fn new(s: ArcFollowS) -> Self {
        Self { s }
    }
}
#[tonic::async_trait]
impl lib::proto::user::v1::follow_server::Follow for FollowGrpc {
    async fn set(
        &self,
        request: tonic::Request<lib::proto::user::v1::SetReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::Empty>, tonic::Status> {
        let req = request.into_inner();
        self.s
            .set_follow(&req.src_id, &req.target_id, req.following)
            .await?;
        Ok(Response::new(lib::proto::user::v1::Empty {}))
    }

    async fn list(
        &self,
        request: tonic::Request<lib::proto::user::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::user::v1::IdsRes>, tonic::Status> {
        let req = request.into_inner();
        let ids = self.s.list_follow(&req.id).await?;
        Ok(Response::new(lib::proto::user::v1::IdsRes {
            ids,
            // count: 0,
        }))
    }
}
