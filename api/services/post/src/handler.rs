use crate::state::ArcState;
use lib::errors::ServiceError;
use lib::proto::post::v1::ListRes;
use lib::proto::post::v1::Post;
use tonic::{Response, Status};
use uuid::Uuid;

pub struct AppService {
    pub s: ArcState,
}

impl AppService {
    pub fn new(s: ArcState) -> Self {
        Self { s }
    }
}

#[tonic::async_trait]
impl lib::proto::post::v1::post_service_server::PostService for AppService {
    async fn create(
        &self,
        request: tonic::Request<lib::proto::post::v1::CreateReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Post>, tonic::Status> {
        let req = request.into_inner();
        let post = self.s.post_service.s_create_post(req).await?;

        Ok(Response::new(post))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::post::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Post>, tonic::Status> {
        let req = request.into_inner();
        let ok = self.s.post_service.s_delete_post(req).await?;

        if ok {
            Ok(Response::new(Post::default()))
        } else {
            Err(Status::not_found("post not found"))
        }
    }

    async fn get(
        &self,
        request: tonic::Request<lib::proto::post::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Post>, tonic::Status> {
        let req = request.into_inner();
        let row = self.s.post_service.s_get_post(req).await?;

        match row {
            Some(post) => Ok(Response::new(post)),
            None => Err(Status::not_found("post not found")),
        }
    }

    async fn list(
        &self,
        request: tonic::Request<lib::proto::post::v1::ListReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::ListRes>, tonic::Status> {
        let req = request.into_inner();

        let uuid = Uuid::parse_str(&req.user_id).map_err(|e| ServiceError::Infra(e.into()))?;

        let limit = req.limit.clamp(1, 100);
        let cursor = if req.cursor.is_empty() {
            None
        } else {
            Some(req.cursor)
        };

        let (posts, next_cursor) = self.s.post_service.s_list_post(uuid, limit, cursor).await?;

        Ok(Response::new(ListRes {
            posts,
            next_cursor: next_cursor.unwrap_or_default(),
        }))
    }
}
