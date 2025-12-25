mod pg;

use lib::errors::InfraError;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

pub use pg::PgRepo;
pub type ArcUserR = Arc<dyn UserT>;
pub type ArcFollowR = Arc<dyn FollowT>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct UserDb {
    pub id: Uuid,
    pub sub: String,
    pub email: String,
    pub nickname: Option<String>, // unique
    pub avatar: Option<String>,
    pub created_at: OffsetDateTime,
}

#[tonic::async_trait]
pub trait UserT: Send + Sync {
    async fn insert(&self, sub: &str, email: &str) -> Result<UserDb, InfraError>;
    async fn delete_id(&self, id: &Uuid) -> Result<bool, InfraError>;
    async fn find_id(&self, id: &Uuid) -> Result<Option<UserDb>, InfraError>;
    async fn find_sub(&self, sub: &str) -> Result<Option<UserDb>, InfraError>;
    async fn find_bulk_ids(&self, ids: &[Uuid]) -> Result<Vec<UserDb>, InfraError>;
    async fn update(
        &self,
        id: &Uuid,
        nickname: Option<&str>,
        avatar: Option<&str>,
    ) -> Result<UserDb, InfraError>;
}

#[tonic::async_trait]
pub trait FollowT: Send + Sync {
    async fn follow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<(), InfraError>;
    async fn unfollow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<(), InfraError>;
    async fn list_following_ids(&self, src_id: &Uuid) -> Result<Vec<Uuid>, InfraError>;
}
