use crate::repo::PostDb;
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

fn to_proto(db: PostDb) -> lib::proto::post::v1::Post {
    lib::proto::post::v1::Post {
        id: db.id.to_string(),
        author_id: db.author_id.to_string(),
        content: db.content,
        media_url: db.media_url.unwrap_or_default(),
        created_at: db
            .created_at
            .format(&time::format_description::well_known::Rfc3339)
            .expect("RFC3339"),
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
            .await
            .map(to_proto)?;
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
        let res = self.s.get_post(&req.id).await.map(to_proto)?;
        Ok(Response::new(res))
    }

    async fn list(
        &self,
        request: tonic::Request<lib::proto::post::v1::ListReq>,
    ) -> std::result::Result<tonic::Response<lib::proto::post::v1::ListRes>, tonic::Status> {
        let req = request.into_inner();
        let post = self.s.list_post(&req.user_id).await?;
        let posts = post.into_iter().map(to_proto).collect();
        Ok(Response::new(ListRes { posts }))
    }
}
