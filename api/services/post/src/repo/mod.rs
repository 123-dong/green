mod pg;

use lib::errors::InfraError;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

pub use pg::PgRepo;
pub type ArcPostRepo = Arc<dyn PostRepo>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PostDb {
    pub id: Uuid,
    pub src_id: Uuid,
    pub content: String,
    pub media_url: Option<String>,
    pub created_at: OffsetDateTime,
}

#[tonic::async_trait]
pub trait PostRepo: Send + Sync {
    async fn insert(
        &self,
        src_id: &Uuid,
        content: &str,
        media_url: Option<&str>,
    ) -> Result<PostDb, InfraError>;
    async fn find_id(&self, id: &Uuid) -> Result<Option<PostDb>, InfraError>;
    async fn delete_id(&self, id: &Uuid) -> Result<bool, InfraError>;
    async fn list_ids(&self, id: &Uuid) -> Result<Vec<PostDb>, InfraError>;
}
