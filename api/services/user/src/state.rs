use crate::config::DevConfig;
use crate::repository::AppRepo;
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use std::sync::Arc;
use tracing::info;

pub type ArcState = Arc<AppState>;

pub struct AppState {
    pub c: DevConfig,
    pub r: AppRepo,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        info!("[~] AppState");

        let c = DevConfig::new()?;
        let p = init_pg_pool(&c.database_url, 5).await?;
        let r = AppRepo::new(p);

        info!("[OK] AppState");
        Ok(Arc::new(Self { c, r }))
    }
}
