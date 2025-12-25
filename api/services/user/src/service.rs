use crate::repo::{ArcFollowR, ArcUserR, UserDb};
use lib::errors::{InfraError, ServiceError};
use std::sync::Arc;
use uuid::Uuid;

pub type ArcUserS = Arc<UserS>;
pub type ArcFollowS = Arc<FollowS>;

pub struct UserS {
    r: ArcUserR,
}

impl UserS {
    pub fn new(r: ArcUserR) -> Self {
        Self { r }
    }

    pub async fn create_user(&self, sub: &str, email: &str) -> Result<UserDb, ServiceError> {
        let u = self.r.insert(sub, email).await?;
        Ok(u)
    }

    pub async fn find_user(&self, key: &str) -> Result<UserDb, ServiceError> {
        if let Ok(uuid) = Uuid::parse_str(key) {
            if let Some(user) = self.r.find_id(&uuid).await? {
                return Ok(user);
            }
        }

        let user = self
            .r
            .find_sub(key)
            .await?
            .ok_or_else(|| ServiceError::NotFound(key.into()))?;

        Ok(user)
    }

    pub async fn update_user(
        &self,
        id: &str,
        nickname: Option<&str>,
        avatar: Option<&str>,
    ) -> Result<UserDb, ServiceError> {
        let uuid = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let u = self.r.update(&uuid, nickname, avatar).await?;
        Ok(u)
    }

    pub async fn get_bulk_user(&self, ids: &[String]) -> Result<Vec<UserDb>, ServiceError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        // parse ids → Vec<Uuid>
        let uuids: Vec<Uuid> = ids
            .iter()
            .map(|id| Uuid::parse_str(id).map_err(InfraError::from))
            .collect::<Result<_, _>>()?;

        let users = self.r.find_bulk_ids(&uuids).await?;
        Ok(users)
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), ServiceError> {
        let id = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let del = self.r.delete_id(&id).await?;
        if del {
            Ok(())
        } else {
            Err(ServiceError::NotFound(id.into()))
        }
    }
}

pub struct FollowS {
    r: ArcFollowR,
}
impl FollowS {
    pub fn new(r: ArcFollowR) -> Self {
        Self { r }
    }

    pub async fn set_follow(
        &self,
        src_id: &str,
        target_id: &str,
        set: bool,
    ) -> Result<(), ServiceError> {
        let a = Uuid::parse_str(&src_id).map_err(InfraError::from)?;
        let b = Uuid::parse_str(&target_id).map_err(InfraError::from)?;

        if set {
            self.r.follow(&a, &b).await?;
            Ok(())
        } else {
            self.r.unfollow(&a, &b).await?;
            Ok(())
        }
    }

    pub async fn list_follow(&self, src_id: &str) -> Result<Vec<String>, ServiceError> {
        let src_id = Uuid::parse_str(&src_id).map_err(InfraError::from)?;
        let u = self.r.list_following_ids(&src_id).await?;
        let ids = u.into_iter().map(Into::into).collect();
        Ok(ids)
    }
}
