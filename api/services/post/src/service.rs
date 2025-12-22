use crate::repo::{ArcPostRepo, PostDb};
use lib::errors::{InfraError, ServiceError};
use std::sync::Arc;
use uuid::Uuid;

pub type ArcPostSvc = Arc<PostSvc>;

pub struct PostSvc {
    r: ArcPostRepo,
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
    ) -> Result<PostDb, ServiceError> {
        let id = Uuid::parse_str(&author_id).map_err(InfraError::from)?;
        let post = self.r.create(&id, content, media_url).await?;
        Ok(post)
    }

    pub async fn get_post(&self, id: &str) -> Result<PostDb, ServiceError> {
        let uuid = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let post = self
            .r
            .get_by_id(&uuid)
            .await?
            .ok_or_else(|| ServiceError::NotFound(uuid.into()))?;
        Ok(post)
    }

    pub async fn delete_post(&self, id: &str) -> Result<(), ServiceError> {
        let uuid = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let del = self.r.delete_by_id(&uuid).await?;
        if del {
            Ok(())
        } else {
            Err(ServiceError::NotFound(uuid.into()))
        }
    }

    pub async fn list_post(&self, id: &str) -> Result<Vec<PostDb>, ServiceError> {
        let uuid = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let post = self.r.list_by_id(&uuid).await?;
        Ok(post)
    }
}
