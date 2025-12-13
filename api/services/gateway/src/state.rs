use crate::config::AppConfig;
use lib::errors::InfraError;
use lib::proto::post::v1::post_service_client::PostServiceClient;
use lib::proto::user::v1::user_service_client::UserServiceClient;
use std::sync::Arc;
use std::time::Duration;
use tonic::transport::Channel;
use tracing::info;

pub type ArcState = Arc<AppState>;

pub struct AppState {
    pub c: AppConfig,
    pub http_client: reqwest::Client,
    pub user_grpc: UserServiceClient<Channel>,
    pub post_grpc: PostServiceClient<Channel>,
    pub jwt_pk: Vec<u8>,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        info!("[~] AppState");
        let c = AppConfig::new()?;

        let http_client = reqwest::Client::builder()
            .cookie_store(true)
            .pool_idle_timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(10)
            .timeout(Duration::from_secs(5))
            .build()?;

        // User channel
        let user_channel = Channel::from_shared(c.user_addr.clone())?
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(5))
            .tcp_keepalive(Some(Duration::from_secs(30)))
            .connect_lazy();

        let user_grpc = UserServiceClient::new(user_channel);

        // Post channel
        let post_channel = Channel::from_shared(c.post_addr.clone())?
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(5))
            .tcp_keepalive(Some(Duration::from_secs(30)))
            .connect_lazy();

        let post_grpc = PostServiceClient::new(post_channel);

        let jwt_pk = http_client
            .get(format!("{}/auth/pk", c.auth_addr))
            .send()
            .await?
            .text()
            .await?
            .into_bytes();
        info!("[JWT] fetching public key from auth service");

        info!("[OK] AppState");
        Ok(Arc::new(Self {
            c,
            http_client,
            jwt_pk,
            user_grpc,
            post_grpc,
        }))
    }
}
