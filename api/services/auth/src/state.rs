use crate::config::DevConfig;
use lib::errors::InfraError;
use lib::proto::user::v1::user_service_client::UserServiceClient;
use openidconnect::core::{CoreClient, CoreProviderMetadata};
use openidconnect::reqwest::async_http_client;
use openidconnect::{ClientId, ClientSecret, IssuerUrl, RedirectUrl};
use std::sync::Arc;
use std::time::Duration;
use tonic::transport::Channel;
use tracing::info;

pub type ArcState = Arc<AppState>;

pub struct AppState {
    pub c: DevConfig,
    pub oidc_client: CoreClient,
    pub public_key: Vec<u8>,
    pub private_key: Vec<u8>,
    pub user_grpc: UserServiceClient<Channel>,
    // pub http_client: reqwest::Client,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        info!("[~] AppState");

        let c = DevConfig::new()?;

        let provider_metadata = CoreProviderMetadata::discover_async(
            IssuerUrl::new("https://accounts.google.com".to_string())?,
            async_http_client,
        )
        .await
        .map_err(|_| InfraError::Other("missing issuer url".to_string()))?;

        let oidc_client = CoreClient::from_provider_metadata(
            provider_metadata,
            ClientId::new(c.google_client_id.clone()),
            Some(ClientSecret::new(c.google_client_secret.clone())),
        )
        .set_redirect_uri(RedirectUrl::new(c.google_redirect_url.clone())?);

        // gRPC channel with explicit tuning
        let channel = Channel::from_shared(c.user_addr.clone())?
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(5))
            .tcp_keepalive(Some(Duration::from_secs(30)))
            .connect_lazy();

        let user_grpc = UserServiceClient::new(channel);

        // let http_client = reqwest::Client::builder()
        //     .timeout(Duration::from_secs(5))
        //     .build()?;

        info!("[OK] AppState");
        Ok(Arc::new(Self {
            c: c.clone(),
            oidc_client,
            public_key: c.public_pem,
            private_key: c.private_pem,
            user_grpc,
            // http_client,
        }))
    }
}
