use crate::repository::PostRepo;
use lib::errors::{InfraError, ServiceError};
use lib::proto::post::v1::{CreateReq, IdReq, Post};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

#[derive(Clone)]
pub struct PostService {
    r: PostRepo,
}

impl PostService {
    pub fn new(repo: PostRepo) -> Self {
        Self { r: repo }
    }

    pub async fn s_create_post(&self, req: CreateReq) -> Result<Post, ServiceError> {
        let author_id = Uuid::parse_str(&req.author_id).map_err(InfraError::from)?;
        let row = self
            .r
            .r_create_post(
                author_id,
                req.content,
                if req.media_url.is_empty() {
                    None
                } else {
                    Some(req.media_url)
                },
            )
            .await
            .map_err(ServiceError::Infra)?;

        Ok(row.into())
    }

    pub async fn s_get_post(&self, req: IdReq) -> Result<Option<Post>, ServiceError> {
        let id = Uuid::parse_str(&req.id).map_err(InfraError::from)?;

        let row = self.r.r_get_id(id).await.map_err(ServiceError::Infra)?;
        Ok(row.map(Into::into))
    }

    pub async fn s_delete_post(&self, req: IdReq) -> Result<bool, ServiceError> {
        let id = Uuid::parse_str(&req.id).map_err(InfraError::from)?;

        let ok = self.r.r_delete_id(id).await.map_err(ServiceError::Infra)?;
        Ok(ok)
    }

    pub async fn s_list_post(
        &self,
        user_id: Uuid,
        limit: i32,
        cursor: Option<String>,
    ) -> Result<(Vec<Post>, Option<String>), ServiceError> {
        let limit = limit.clamp(1, 100) as i64;

        let follow_ids = self.r.r_get_follow_ids(user_id).await?;

        if follow_ids.is_empty() {
            return Ok((vec![], None));
        }

        let (cursor_ts, cursor_id) = match cursor {
            Some(c) => match decode_cursor(&c) {
                Some((ts, id)) => (Some(ts), Some(id)),
                None => return Err(ServiceError::InvalidArgument("invalid cursor".into())),
            },
            None => (None, None),
        };

        let rows = self
            .r
            .r_list(follow_ids, limit, cursor_ts, cursor_id)
            .await?;
        let next_cursor = rows.last().map(|p| encode_cursor(p.created_at, p.id));
        let items: Vec<Post> = rows.into_iter().map(Into::into).collect();

        Ok((items, next_cursor))
    }
}

fn encode_cursor(ts: OffsetDateTime, id: Uuid) -> String {
    format!("{}_{}", ts.format(&Rfc3339).unwrap(), id)
}

fn decode_cursor(cursor: &str) -> Option<(OffsetDateTime, Uuid)> {
    let mut parts = cursor.splitn(2, '_');
    let ts_str = parts.next()?;
    let id_str = parts.next()?;
    let ts = OffsetDateTime::parse(ts_str, &Rfc3339).ok()?;
    let id = Uuid::parse_str(id_str).ok()?;
    Some((ts, id))
}
