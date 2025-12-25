use crate::repo::{FollowT, UserDb, UserT};
use lib::db::DbPool;
use lib::errors::InfraError;
use uuid::Uuid;

pub struct PgRepo {
    p: DbPool,
}
impl PgRepo {
    pub fn new(p: DbPool) -> Self {
        Self { p }
    }
}
#[tonic::async_trait]
impl UserT for PgRepo {
    async fn insert(&self, sub: &str, email: &str) -> Result<UserDb, InfraError> {
        let user = sqlx::query_as!(
            UserDb,
            "INSERT INTO users (sub, email)
            VALUES ($1, $2)
            RETURNING *",
            sub,
            email,
        )
        .fetch_one(&self.p)
        .await?;
        Ok(user)
    }

    async fn find_id(&self, id: &Uuid) -> Result<Option<UserDb>, InfraError> {
        let user = sqlx::query_as!(UserDb, "SELECT * FROM users WHERE id = $1", id)
            .fetch_optional(&self.p)
            .await?;
        Ok(user)
    }

    async fn find_sub(&self, sub: &str) -> Result<Option<UserDb>, InfraError> {
        let user = sqlx::query_as!(UserDb, "SELECT * FROM users WHERE sub = $1", sub)
            .fetch_optional(&self.p)
            .await?;
        Ok(user)
    }

    async fn delete_id(&self, id: &Uuid) -> Result<bool, InfraError> {
        let del = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.p)
            .await?;
        Ok(del.rows_affected() > 0)
    }

    async fn find_bulk_ids(&self, ids: &[Uuid]) -> Result<Vec<UserDb>, InfraError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let users = sqlx::query_as!(UserDb, "SELECT * FROM users WHERE id = ANY($1)", ids)
            .fetch_all(&self.p)
            .await?;
        Ok(users)
    }

    async fn update(
        &self,
        id: &Uuid,
        nickname: Option<&str>,
        avatar: Option<&str>,
    ) -> Result<UserDb, InfraError> {
        let user = sqlx::query_as!(
            UserDb,
            "UPDATE users
            SET
                nickname = COALESCE($2, nickname),
                avatar   = COALESCE($3, avatar)
            WHERE id = $1
            RETURNING *",
            id,
            nickname,
            avatar
        )
        .fetch_one(&self.p)
        .await?;
        Ok(user)
    }
}

#[tonic::async_trait]
impl FollowT for PgRepo {
    async fn follow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<(), InfraError> {
        sqlx::query!(
            "INSERT INTO follows (src_id, target_id)
            VALUES ($1, $2) 
            ON CONFLICT DO NOTHING",
            src_id,
            target_id
        )
        .execute(&self.p)
        .await?;
        Ok(())
    }

    async fn unfollow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<(), InfraError> {
        sqlx::query!(
            "DELETE FROM follows
            WHERE src_id = $1 AND target_id = $2",
            src_id,
            target_id
        )
        .execute(&self.p)
        .await?;
        Ok(())
    }

    async fn list_following_ids(&self, src_id: &Uuid) -> Result<Vec<Uuid>, InfraError> {
        let ids = sqlx::query_scalar!("SELECT target_id FROM follows WHERE src_id = $1", src_id)
            .fetch_all(&self.p)
            .await?;
        Ok(ids)
    }
}
