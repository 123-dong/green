use lib::errors::InfraError;
use lib::util::read_env;
use std::net::SocketAddr;
use tracing::info;

pub struct AppConfig {
    pub server_addr: SocketAddr,
    pub database_url: String,
}

impl AppConfig {
    pub fn new() -> Result<Self, InfraError> {
        let dir = env!("CARGO_MANIFEST_DIR");
        let server_addr = read_env(&dir, "SERVER_ADDR")?.parse()?;
        let database_url = read_env(&dir, "DATABASE_URL")?;

        info!("[OK] Config");
        Ok(Self {
            server_addr,
            database_url,
        })
    }
}
