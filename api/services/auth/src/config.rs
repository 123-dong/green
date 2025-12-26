use lib::errors::InfraError;
use lib::util::ConfigUtil;
use tracing::info;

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
        ConfigUtil::new_dotenvy(dir);
        info!("[OK] Config");
        Ok(Self {
            server_addr: ConfigUtil::get_env("SERVER_ADDR")?,
            user_addr: ConfigUtil::format_url(&ConfigUtil::get_env("USER_SERVICE_ADDR")?),
            public_pem: ConfigUtil::read_file(dir, "public.pem")?,
            private_pem: ConfigUtil::read_file(dir, "private.pem")?,
            google_client_id: ConfigUtil::get_env("GOOGLE_CLIENT_ID")?,
            google_client_secret: ConfigUtil::get_env("GOOGLE_CLIENT_SECRET")?,
            google_redirect_url: ConfigUtil::format_url(&ConfigUtil::get_env(
                "GOOGLE_REDIRECT_URL",
            )?),
            client_redirect_url: ConfigUtil::format_url(&ConfigUtil::get_env(
                "CLIENT_REDIRECT_URL",
            )?),
        })
    }
}
