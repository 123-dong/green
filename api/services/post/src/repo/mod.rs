mod pg;

use lib::errors::InfraError;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

pub use pg::PgPostRepo;
pub type ArcRepo = Arc<dyn AppRepo>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PostDb {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub media_url: Option<String>,
    pub created_at: OffsetDateTime,
}

#[tonic::async_trait]
pub trait AppRepo: Send + Sync {
    async fn create(
        &self,
        author_id: &Uuid,
        content: &str,
        media_url: Option<&str>,
    ) -> Result<PostDb, InfraError>;

    async fn get_by_id(&self, id: &Uuid) -> Result<Option<PostDb>, InfraError>;

    async fn delete_by_id(&self, id: &Uuid) -> Result<bool, InfraError>;

    async fn list_by_id(&self, id: &Uuid) -> Result<Vec<PostDb>, InfraError>;
}
