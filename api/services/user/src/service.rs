use crate::repository::UserRow;
use crate::state::ArcState;
use lib::errors::{InfraError, ServiceError};
use lib::proto::user::v1::User;
use uuid::Uuid;

impl From<UserRow> for lib::proto::user::v1::User {
    fn from(u: UserRow) -> Self {
        Self {
            id: u.id.to_string(),
            sub: u.sub.unwrap_or_default(),
            email: u.email,
            name: u.name.unwrap_or_default(),
            created_at: u.created_at.to_string(),
        }
    }
}

#[derive(Clone)]
pub struct AppService {
    s: ArcState,
}

impl AppService {
    pub fn new(s: ArcState) -> Self {
        Self { s }
    }

    pub async fn create_user(
        &self,
        sub: &str,
        email: &str,
        name: &str,
    ) -> Result<User, ServiceError> {
        let u = self.s.r.create(sub, email, name).await?;
        Ok(u.into())
    }

    pub async fn get_user_sub(&self, sub: &str) -> Result<User, ServiceError> {
        let u = self
            .s
            .r
            .get_by_sub(sub)
            .await?
            .ok_or_else(|| ServiceError::NotFound(sub.to_string()))?;
        Ok(u.into())
    }

    // pub async fn get_user_id(&self, id: &str) -> Result<User, ServiceError> {
    //     let a = Uuid::parse_str(&id).map_err(InfraError::from)?;
    //     let u = self
    //         .s
    //         .r
    //         .get_by_id(a)
    //         .await?
    //         .ok_or_else(|| ServiceError::NotFound(id.to_string()))?;
    //     Ok(u.into())
    // }

    pub async fn delete_user(&self, id: Uuid) -> Result<(), ServiceError> {
        self.s.r.delete_by_id(id).await?;
        Ok(())
    }

    pub async fn set_follow(
        &self,
        follower: &str,
        followee: &str,
        state: bool,
    ) -> Result<(), ServiceError> {
        let a = Uuid::parse_str(&follower).map_err(InfraError::from)?;
        let b = Uuid::parse_str(&followee).map_err(InfraError::from)?;
        if state {
            self.s.r.follow(&a, &b).await?;
        } else {
            self.s.r.unfollow(&a, &b).await?;
        }
        Ok(())
    }

    pub async fn list_follow(&self, id: &str) -> Result<Vec<String>, ServiceError> {
        let a = Uuid::parse_str(id).map_err(InfraError::from)?;
        self.s.r.get_by_id(a).await?;
        let ids = self.s.r.list_follow_by_id(a).await?;
        let out = ids.into_iter().map(|u| u.to_string()).collect();
        Ok(out)
    }
}
