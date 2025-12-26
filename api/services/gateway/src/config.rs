use lib::errors::InfraError;
use lib::util::ConfigUtil;
use tracing::info;

pub struct AppConfig {
    pub server_addr: String,
    pub user_addr: String,
    pub post_addr: String,
    pub auth_addr: String,
}
impl AppConfig {
    pub fn new() -> Result<Self, InfraError> {
        let dir = env!("CARGO_MANIFEST_DIR");
        ConfigUtil::new_dotenvy(dir);
        info!("[OK] Config");
        Ok(Self {
            server_addr: ConfigUtil::get_env("SERVER_ADDR")?,
            user_addr: ConfigUtil::format_url(&ConfigUtil::get_env("USER_SERVICE_ADDR")?),
            post_addr: ConfigUtil::format_url(&ConfigUtil::get_env("POST_SERVICE_ADDR")?),
            auth_addr: ConfigUtil::format_url(&ConfigUtil::get_env("AUTH_SERVICE_ADDR")?),
        })
    }
}
