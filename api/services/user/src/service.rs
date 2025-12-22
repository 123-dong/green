use crate::repo::{ArcFollowRepo, ArcUserRepo, UserDb};
use lib::errors::{InfraError, ServiceError};
use std::sync::Arc;
use uuid::Uuid;

pub type ArcUserSvc = Arc<UserSvc>;
pub type ArcFollowSvc = Arc<FollowSvc>;

pub struct UserSvc {
    r: ArcUserRepo,
}

impl UserSvc {
    pub fn new(r: ArcUserRepo) -> Self {
        Self { r }
    }

    pub async fn create_user(
        &self,
        sub: &str,
        email: &str,
        name: &str,
    ) -> Result<UserDb, ServiceError> {
        let u = self.r.create(sub, email, name).await?;
        Ok(u.into())
    }

    pub async fn find_id_user(&self, id: &str) -> Result<UserDb, ServiceError> {
        let uuid = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let user = self
            .r
            .find_by_id(&uuid)
            .await?
            .ok_or_else(|| ServiceError::NotFound(uuid.into()))?;
        Ok(user)
    }

    pub async fn find_sub_user(&self, sub: &str) -> Result<UserDb, ServiceError> {
        let user = self
            .r
            .find_by_sub(&sub)
            .await?
            .ok_or_else(|| ServiceError::NotFound(sub.into()))?;
        Ok(user)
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

        let users = self.r.get_bulk_ids(&uuids).await?;
        Ok(users)
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), ServiceError> {
        let id = Uuid::parse_str(&id).map_err(InfraError::from)?;
        let del = self.r.delete_by_id(&id).await?;
        if del {
            Ok(())
        } else {
            Err(ServiceError::NotFound(id.into()))
        }
    }
}

pub struct FollowSvc {
    r: ArcFollowRepo,
}
impl FollowSvc {
    pub fn new(r: ArcFollowRepo) -> Self {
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
        let u = self.r.list_follow_ids(&src_id).await?;
        let ids = u.into_iter().map(Into::into).collect();
        Ok(ids)
    }
}
