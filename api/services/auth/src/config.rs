use lib::errors::InfraError;
use lib::util::{read_env, read_from};
use tracing::info;

#[derive(Clone)]
pub struct AppConfig {
    pub server_addr: String,
    pub user_addr: String,
    pub public_pem: Vec<u8>,
    pub private_pem: Vec<u8>,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_url: String,
    pub client_redirect_url: String,
}

impl AppConfig {
    pub fn new() -> Result<Self, InfraError> {
        let dir = env!("CARGO_MANIFEST_DIR");

        let cfg = Self {
            server_addr: read_env(dir, "SERVER_ADDR")?,
            user_addr: read_env(dir, "USER_SERVICE_ADDR")?,
            public_pem: read_from(dir, "public.pem")?,
            private_pem: read_from(dir, "private.pem")?,
            google_client_id: read_env(dir, "GOOGLE_CLIENT_ID")?,
            google_client_secret: read_env(dir, "GOOGLE_CLIENT_SECRET")?,
            google_redirect_url: read_env(dir, "GOOGLE_REDIRECT_URL")?,
            client_redirect_url: read_env(dir, "CLIENT_REDIRECT_URL")?,
        };

        info!("[OK] Config");
        Ok(cfg)
    }
}
