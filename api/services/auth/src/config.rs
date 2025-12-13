use lib::errors::InfraError;
use lib::util::{read_env, read_from};
use tracing::info;

#[derive(Clone)]
pub struct DevConfig {
    pub server_addr: String,
    pub public_pem: Vec<u8>,
    pub private_pem: Vec<u8>,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_url: String,
    pub client_redirect_url: String,
    pub user_addr: String,
}

impl DevConfig {
    pub fn new() -> Result<Self, InfraError> {
        info!("[~] Config");
        let dir_path = env!("CARGO_MANIFEST_DIR");
        let server_addr = read_env(dir_path, "SERVER_ADDR")?;
        let public_pem = read_from(dir_path, "public.pem")?;
        let private_pem = read_from(dir_path, "private.pem")?;

        let google_client_id = read_env(dir_path, "GOOGLE_CLIENT_ID")?;
        let google_client_secret = read_env(dir_path, "GOOGLE_CLIENT_SECRET")?;
        let google_redirect_url = read_env(dir_path, "GOOGLE_REDIRECT_URL")?;
        let client_redirect_url = read_env(dir_path, "CLIENT_REDIRECT_URL")?;
        let user_addr = read_env(dir_path, "USER_SERVICE_ADDR")?;

        info!("[OK] Config");
        Ok(Self {
            public_pem,
            private_pem,
            google_redirect_url,
            google_client_id,
            google_client_secret,
            server_addr,
            user_addr,
            client_redirect_url,
        })
    }
}
