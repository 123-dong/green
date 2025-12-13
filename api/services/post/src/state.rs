use crate::config::DevConfig;
use crate::repository::PostRepo;
use crate::service::PostService;
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use std::sync::Arc;
use tracing::info;

pub type ArcState = Arc<AppState>;

pub struct AppState {
    pub cf: DevConfig,
    pub post_service: PostService,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        info!("[~] AppState");

        let cf = DevConfig::new()?;
        let pool = init_pg_pool(&cf.database_url, 5).await?;
        let repo = PostRepo::new(pool.clone());
        let post_service = PostService::new(repo);

        info!("[OK] AppState");
        Ok(Arc::new(Self { cf, post_service }))
    }
}
