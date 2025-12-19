use crate::repo::{ArcPostRepo, PostDb};
use lib::errors::{InfraError, ServiceError};
use lib::proto::post::v1::Post;
use std::sync::Arc;
use uuid::Uuid;

pub type ArcPostSvc = Arc<PostSvc>;

pub struct PostSvc {
    r: ArcPostRepo,
}

impl From<PostDb> for lib::proto::post::v1::Post {
    fn from(value: PostDb) -> Self {
        Self {
            id: value.id.to_string(),
            author_id: value.author_id.to_string(),
            content: value.content,
            media_url: value.media_url.unwrap_or_default(),
            created_at: value.created_at.to_string(),
        }
    }
}

impl PostSvc {
    pub fn new(r: ArcPostRepo) -> Self {
        Self { r }
    }

    pub async fn create_post(
        &self,
        author_id: &str,
        content: &str,
        media_url: Option<&str>,
    ) -> Result<Post, ServiceError> {
        let id = Uuid::parse_str(&author_id).map_err(InfraError::from)?;
        let res = self.r.create(&id, content, media_url).await?;
        Ok(res.into())
    }

    pub async fn get_post(&self, id: &str) -> Result<Post, ServiceError> {
        let id = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let res = self
            .r
            .get_by_id(&id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(id.into()))?;
        Ok(res.into())
    }

    pub async fn delete_post(&self, id: &str) -> Result<(), ServiceError> {
        let id = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let del = self.r.delete_by_id(&id).await?;
        if del {
            Ok(())
        } else {
            Err(ServiceError::NotFound(id.into()))
        }
    }

    pub async fn list_post(&self, id: &str) -> Result<Vec<Post>, ServiceError> {
        let id = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let post = self.r.list_by_id(&id).await?;
        let posts = post.into_iter().map(|p| p.into()).collect();

        Ok(posts)
    }
}
