use lib::errors::InfraError;
use lib::util::read_env;
use tracing::info;

pub struct AppConfig {
    pub server_addr: String,
    pub user_addr: String,
    pub post_addr: String,
    pub auth_addr: String,
}

impl AppConfig {
    pub fn new() -> Result<Self, InfraError> {
        info!("[~] Config");
        let dir = env!("CARGO_MANIFEST_DIR");
        let server_addr = read_env(&dir, "SERVER_ADDR")?;

        let user_addr = read_env(&dir, "USER_SERVICE_ADDR")?;
        let post_addr = read_env(&dir, "POST_SERVICE_ADDR")?;
        let auth_addr = read_env(&dir, "AUTH_SERVICE_ADDR")?;

        info!("[OK] Config");
        Ok(Self {
            server_addr,
            user_addr,
            post_addr,
            auth_addr,
        })
    }
}
