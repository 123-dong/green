use lib::db::DbPool;
use lib::errors::InfraError;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct UserRow {
    pub id: Uuid,
    pub sub: Option<String>,
    pub email: String,
    pub name: Option<String>,
    pub password: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Clone)]
pub struct AppRepo {
    pool: DbPool,
}

impl AppRepo {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, sub: &str, email: &str, name: &str) -> Result<UserRow, InfraError> {
        let user = sqlx::query_as!(
            UserRow,
            "INSERT INTO users (sub, email, name)
            VALUES ($1, $2, $3)
            ON CONFLICT (sub) DO NOTHING 
            RETURNING *",
            sub,
            email,
            name
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(u) = user {
            return Ok(u);
        }

        let u = sqlx::query_as!(UserRow, "SELECT * FROM users WHERE sub = $1", sub)
            .fetch_one(&self.pool)
            .await?;

        Ok(u)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<UserRow>, InfraError> {
        let u = sqlx::query_as!(
            UserRow,
            "SELECT *
            FROM users
            WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(u)
    }

    pub async fn get_by_sub(&self, sub: &str) -> Result<Option<UserRow>, InfraError> {
        let u = sqlx::query_as!(
            UserRow,
            "SELECT *
            FROM users
            WHERE sub = $1",
            sub
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(u)
    }

    pub async fn delete_by_id(&self, id: Uuid) -> Result<bool, InfraError> {
        let res = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn follow(&self, follower: &Uuid, followee: &Uuid) -> Result<bool, InfraError> {
        let res = sqlx::query!(
            r#"
        INSERT INTO follows (follower, followee)
        VALUES ($1, $2)
        ON CONFLICT DO NOTHING
        "#,
            follower,
            followee
        )
        .execute(&self.pool)
        .await?;

        Ok(res.rows_affected() > 0)
    }

    pub async fn unfollow(&self, follower: &Uuid, followee: &Uuid) -> Result<bool, InfraError> {
        let res = sqlx::query!(
            r#"
        DELETE FROM follows
        WHERE follower = $1 AND followee = $2
        "#,
            follower,
            followee
        )
        .execute(&self.pool)
        .await?;

        Ok(res.rows_affected() > 0)
    }

    pub async fn list_follow_by_id(&self, follower: Uuid) -> Result<Vec<Uuid>, InfraError> {
        let rows = sqlx::query!("SELECT followee FROM follows WHERE follower = $1", follower)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| r.followee).collect())
    }
}
