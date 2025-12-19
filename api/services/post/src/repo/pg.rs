use crate::repo::{AppRepo, PostDb};
use lib::db::DbPool;
use lib::errors::InfraError;
use uuid::Uuid;

pub struct PgPostRepo {
    p: DbPool,
}
impl PgPostRepo {
    pub fn new(p: DbPool) -> Self {
        Self { p }
    }
}

#[tonic::async_trait]
impl AppRepo for PgPostRepo {
    async fn create(
        &self,
        author_id: &Uuid,
        content: &str,
        media_url: Option<&str>,
    ) -> Result<PostDb, InfraError> {
        let res = sqlx::query_as!(
            PostDb,
            "INSERT INTO posts (author_id, content, media_url)
            VALUES ($1, $2, $3)
            RETURNING *",
            author_id,
            content,
            media_url,
        )
        .fetch_one(&self.p)
        .await?;
        Ok(res)
    }

    async fn delete_by_id(&self, id: &Uuid) -> Result<bool, InfraError> {
        let res = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.p)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    async fn get_by_id(&self, id: &Uuid) -> Result<Option<PostDb>, InfraError> {
        let res = sqlx::query_as!(
            PostDb,
            "SELECT *
            FROM posts
            WHERE id = $1",
            id
        )
        .fetch_optional(&self.p)
        .await?;
        Ok(res)
    }

    async fn list_by_id(&self, id: &Uuid) -> Result<Vec<PostDb>, InfraError> {
        let res = sqlx::query_as!(
            PostDb,
            "SELECT p.id,
            p.author_id,
            p.content,
            p.media_url,
            p.created_at
            FROM posts p
            JOIN follows f ON f.target_id = p.author_id
            JOIN users u ON u.id = p.author_id
            WHERE f.src_id = $1
            ORDER BY p.created_at DESC
            LIMIT 20",
            id
        )
        .fetch_all(&self.p)
        .await?;
        Ok(res)
    }
}
