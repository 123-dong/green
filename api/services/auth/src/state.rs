use crate::config::AppConfig;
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
    pub c: AppConfig,
    pub oidc_client: CoreClient,
    pub user_grpc: UserServiceClient<Channel>,
}

impl AppState {
    pub async fn init() -> Result<Arc<Self>, InfraError> {
        let c = AppConfig::new()?;

        let provider_metadata = CoreProviderMetadata::discover_async(
            IssuerUrl::new("https://accounts.google.com".into())?,
            async_http_client,
        )
        .await
        .map_err(|e| InfraError::Other(format!("missing issUrl: {e}")))?;

        let oidc_client = CoreClient::from_provider_metadata(
            provider_metadata,
            ClientId::new(c.google_client_id.clone()),
            Some(ClientSecret::new(c.google_client_secret.clone())),
        )
        .set_redirect_uri(RedirectUrl::new(c.google_redirect_url.clone())?);

        let channel = Channel::from_shared(c.user_addr.clone())?
            .tcp_keepalive(Some(Duration::from_secs(30)))
            .connect_lazy();
        let user_grpc = UserServiceClient::new(channel);

        info!("[OK] AppState");
        Ok(Arc::new(Self {
            c,
            oidc_client,
            user_grpc,
        }))
    }
}
