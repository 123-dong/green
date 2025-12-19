mod pg;

use lib::errors::InfraError;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

pub use pg::PgUserRepo;
pub type ArcRepo = Arc<dyn AppRepo>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct UserDb {
    pub id: Uuid,
    pub sub: Option<String>,
    pub email: String,
    pub name: Option<String>,
    pub password: Option<String>,
    pub created_at: OffsetDateTime,
}

#[tonic::async_trait]
pub trait AppRepo: Send + Sync {
    async fn create(&self, sub: &str, email: &str, name: &str) -> Result<UserDb, InfraError>;

    async fn find_by_id(&self, id: &Uuid) -> Result<Option<UserDb>, InfraError>;

    async fn find_by_sub(&self, sub: &str) -> Result<Option<UserDb>, InfraError>;

    async fn delete_by_id(&self, id: &Uuid) -> Result<bool, InfraError>;

    async fn follow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<bool, InfraError>;

    async fn unfollow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<bool, InfraError>;

    async fn list_follow_ids(&self, src_id: &Uuid) -> Result<Vec<Uuid>, InfraError>;
}
