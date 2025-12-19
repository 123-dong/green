use crate::service::ArcPostSvc;
use lib::proto::post::v1::ListRes;
use tonic::Response;

pub struct PostGrpc {
    pub s: ArcPostSvc,
}

impl PostGrpc {
    pub fn new(s: ArcPostSvc) -> Self {
        Self { s }
    }
}

#[tonic::async_trait]
impl lib::proto::post::v1::post_service_server::PostService for PostGrpc {
    async fn create(
        &self,
        request: tonic::Request<lib::proto::post::v1::CreateReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Post>, tonic::Status> {
        let req = request.into_inner();
        let res = self
            .s
            .create_post(&req.author_id, &req.content, Some(&req.media_url))
            .await?;
        Ok(Response::new(res))
    }

    async fn delete(
        &self,
        request: tonic::Request<lib::proto::post::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Empty>, tonic::Status> {
        let req = request.into_inner();
        self.s.delete_post(&req.id).await?;
        Ok(Response::new(lib::proto::post::v1::Empty {}))
    }

    async fn get(
        &self,
        request: tonic::Request<lib::proto::post::v1::IdReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::Post>, tonic::Status> {
        let req = request.into_inner();
        let res = self.s.get_post(&req.id).await?;
        Ok(Response::new(res))
    }

    async fn list(
        &self,
        request: tonic::Request<lib::proto::post::v1::ListReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::ListRes>, tonic::Status> {
        let req = request.into_inner();
        let posts = self.s.list_post(&req.user_id).await?;
        Ok(Response::new(ListRes { posts }))
    }
}
