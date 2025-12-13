use lib::db::DbPool;
use lib::errors::InfraError;
use sqlx::QueryBuilder;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

#[derive(Debug, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct PostRow {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub media_url: Option<String>,
    pub created_at: OffsetDateTime,
}
impl From<PostRow> for lib::proto::post::v1::Post {
    fn from(v: PostRow) -> Self {
        Self {
            id: v.id.to_string(),
            author_id: v.author_id.to_string(),
            content: v.content,
            media_url: v.media_url.unwrap_or_default(),
            created_at: v.created_at.format(&Rfc3339).unwrap(),
        }
    }
}

#[derive(Clone)]
pub struct PostRepo {
    pool: DbPool,
}

impl PostRepo {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn r_create_post(
        &self,
        author_id: Uuid,
        content: String,
        media_url: Option<String>,
    ) -> Result<PostRow, InfraError> {
        let q = sqlx::query_as!(
            PostRow,
            "INSERT INTO posts (author_id, content, media_url)
            VALUES ($1, $2, $3)
            RETURNING *",
            author_id,
            content,
            media_url,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(q)
    }

    pub async fn r_get_id(&self, id: Uuid) -> Result<Option<PostRow>, InfraError> {
        let q = sqlx::query_as!(
            PostRow,
            "SELECT *
            FROM posts
            WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(q)
    }

    pub async fn r_delete_id(&self, id: Uuid) -> Result<bool, InfraError> {
        let res = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn r_get_follow_ids(&self, user_id: Uuid) -> Result<Vec<Uuid>, InfraError> {
        let follow_ids =
            sqlx::query_scalar!("SELECT followee FROM follows WHERE follower = $1", user_id)
                .fetch_all(&self.pool)
                .await?;
        Ok(follow_ids)
    }

    pub async fn r_list(
        &self,
        follow_ids: Vec<Uuid>,
        limit: i64,
        cursor_ts: Option<OffsetDateTime>,
        cursor_id: Option<Uuid>,
    ) -> Result<Vec<PostRow>, InfraError> {
        let mut qb = QueryBuilder::new(
            "SELECT id, author_id, content, media_url, created_at FROM posts WHERE author_id = ANY(",
        );

        qb.push_bind(follow_ids);
        qb.push(")");

        if let (Some(ts), Some(id)) = (cursor_ts, cursor_id) {
            qb.push(" AND (created_at < ");
            qb.push_bind(ts);
            qb.push(" OR (created_at = ");
            qb.push_bind(ts);
            qb.push(" AND id < ");
            qb.push_bind(id);
            qb.push("))");
        }

        qb.push(" ORDER BY created_at DESC, id DESC LIMIT ");
        qb.push_bind(limit);

        let query = qb.build_query_as::<PostRow>();
        let posts = query.fetch_all(&self.pool).await?;
        Ok(posts)
    }
}
