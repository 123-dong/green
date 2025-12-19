use crate::repo::{AppRepo, UserDb};
use lib::db::DbPool;
use lib::errors::InfraError;
use uuid::Uuid;

pub struct PgUserRepo {
    p: DbPool,
}
impl PgUserRepo {
    pub fn new(p: DbPool) -> Self {
        Self { p }
    }
}

#[tonic::async_trait]
impl AppRepo for PgUserRepo {
    async fn create(&self, sub: &str, email: &str, name: &str) -> Result<UserDb, InfraError> {
        let user = sqlx::query_as!(
            UserDb,
            r#"
            INSERT INTO users (sub, email, name)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
            sub,
            email,
            name
        )
        .fetch_one(&self.p)
        .await?;

        Ok(user)
    }

    async fn find_by_id(&self, id: &Uuid) -> Result<Option<UserDb>, InfraError> {
        let user = sqlx::query_as!(
            UserDb,
            r#"
            SELECT *
            FROM users
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.p)
        .await?;

        Ok(user)
    }

    async fn find_by_sub(&self, sub: &str) -> Result<Option<UserDb>, InfraError> {
        let user = sqlx::query_as!(
            UserDb,
            r#"
            SELECT *
            FROM users
            WHERE sub = $1
            "#,
            sub
        )
        .fetch_optional(&self.p)
        .await?;

        Ok(user)
    }

    async fn delete_by_id(&self, id: &Uuid) -> Result<bool, InfraError> {
        let r = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.p)
            .await?;

        Ok(r.rows_affected() > 0)
    }

    async fn follow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<bool, InfraError> {
        let r = sqlx::query!(
            r#"
            INSERT INTO follows (src_id, target_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
            src_id,
            target_id
        )
        .execute(&self.p)
        .await?;

        Ok(r.rows_affected() > 0)
    }

    async fn unfollow(&self, src_id: &Uuid, target_id: &Uuid) -> Result<bool, InfraError> {
        let r = sqlx::query!(
            r#"
            DELETE FROM follows
            WHERE src_id = $1 AND target_id = $2
            "#,
            src_id,
            target_id
        )
        .execute(&self.p)
        .await?;

        Ok(r.rows_affected() > 0)
    }

    async fn list_follow_ids(&self, src_id: &Uuid) -> Result<Vec<Uuid>, InfraError> {
        let rows = sqlx::query!("SELECT target_id FROM follows WHERE src_id = $1", src_id)
            .fetch_all(&self.p)
            .await?;
        Ok(rows.into_iter().map(|r| r.target_id).collect())
    }
}
