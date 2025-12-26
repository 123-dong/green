use crate::state::ArcState;
use lib::errors::ServiceError;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Serialize)]
pub struct PostPayload {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
    pub content: String,
    pub media_url: String,
    pub created_at: String,
}

pub struct FeedService;
impl FeedService {
    /// Lấy feed bài viết và gộp thông tin người dùng từ User Service
    pub async fn init_feed(
        state: &ArcState,
        user_id: &str,
    ) -> Result<Vec<PostPayload>, ServiceError> {
        // 1. Lấy danh sách posts từ Post gRPC
        let posts = state.post_grpc.list_by_user_id(user_id).await?;

        // 2. Thu thập danh sách ID người dùng duy nhất để gọi Bulk
        let src_ids: Vec<String> = posts
            .iter()
            .map(|p| p.src_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        // 3. Gọi User Service để lấy thông tin chi tiết (GetBulk)
        let users = state.user_grpc.get_info(src_ids).await?;

        // 4. Tạo Map để tìm kiếm nhanh thông tin user theo ID
        let user_map: HashMap<String, _> = users.into_iter().map(|u| (u.id.clone(), u)).collect();

        // 5. Kết hợp (Merge) dữ liệu bài viết và người dùng
        let payload = posts
            .into_iter()
            .filter_map(|p| {
                let user = user_map.get(&p.src_id)?;
                Some(PostPayload {
                    id: p.id,
                    nickname: user.nickname.clone(),
                    avatar: user.avatar.clone(),
                    content: p.content,
                    media_url: p.media_url,
                    created_at: p.created_at,
                })
            })
            .collect();
        Ok(payload)
    }
}
