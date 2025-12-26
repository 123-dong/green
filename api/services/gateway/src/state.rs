use crate::config::AppConfig;
use crate::grpc::{PostGrpc, UserGrpc, create_channel};
use lib::errors::InfraError;
use std::sync::Arc;
use tracing::info;

pub type ArcState = Arc<AppState>;

pub struct AppState {
    pub c: AppConfig,
    pub jwt_pk: Vec<u8>,
    pub http: reqwest::Client,
    pub user_grpc: UserGrpc,
    pub post_grpc: PostGrpc,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        let c = AppConfig::new()?;

        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        let jwt_pk = http
            .get(format!("{}/auth/pk", c.auth_addr))
            .send()
            .await?
            .text()
            .await?
            .into_bytes();

        let user_grpc = UserGrpc::new(create_channel(&c.user_addr).await?);
        let post_grpc = PostGrpc::new(create_channel(&c.post_addr).await?);

        info!("[OK] AppState");
        Ok(Arc::new(Self {
            c,
            http,
            jwt_pk,
            user_grpc,
            post_grpc,
        }))
    }
}
