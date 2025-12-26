use lib::errors::InfraError;
use lib::util::ConfigUtil;
use std::net::SocketAddr;
use tracing::info;

pub struct AppConfig {
    pub server_addr: SocketAddr,
    pub database_url: String,
}
impl AppConfig {
    pub fn new() -> Result<Self, InfraError> {
        let dir = env!("CARGO_MANIFEST_DIR");
        ConfigUtil::new_dotenvy(dir);
        info!("[OK] Config");
        Ok(Self {
            server_addr: ConfigUtil::get_env("SERVER_ADDR")?.parse()?,
            database_url: ConfigUtil::get_env("DATABASE_URL")?,
        })
    }
}
