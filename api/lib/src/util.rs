use crate::errors::InfraError;
use std::env;
use std::path::Path;
use time::{UtcOffset, macros::format_description};
use tokio::signal::unix::{SignalKind, signal};
use tonic_reflection::server::v1::{ServerReflection, ServerReflectionServer};
use tracing::error;
use tracing_subscriber::fmt::time::OffsetTime;

pub struct ConfigUtil;
impl ConfigUtil {
    pub fn new_dotenvy<P: AsRef<Path>>(path: P) {
        let env_path = path.as_ref().join(".env");
        if let Err(_) = dotenvy::from_path(&env_path) {
            let _ = dotenvy::dotenv();
        }
    }

    pub fn get_env(key: &str) -> Result<String, InfraError> {
        env::var(key).map_err(|_| InfraError::Other(format!("missing env: {}", key)))
    }

    pub fn read_file<P: AsRef<Path>>(path: P, file_name: &str) -> Result<Vec<u8>, InfraError> {
        let full_path = path.as_ref().join(file_name);
        std::fs::read(&full_path).map_err(|e| {
            error!("fail to read {:?}: {}", full_path, e);
            InfraError::Other(format!("not found: {}", file_name))
        })
    }

    pub fn format_url(url: &str) -> String {
        let u = url.trim().trim_end_matches('/');
        if u.is_empty() {
            return String::new();
        }
        if u.starts_with("http://") || u.starts_with("https://") {
            u.into()
        } else {
            format!("http://{}", u)
        }
    }
}

pub fn new_logging() {
    let fmt = format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    let offset = UtcOffset::from_hms(7, 0, 0).expect("Invalid UTC offset for Vietnam");
    let timer = OffsetTime::new(offset, fmt);
    tracing_subscriber::fmt()
        .with_timer(timer)
        .with_target(false)
        .init();
}

pub fn new_refl(
    descriptor: &[u8],
) -> Result<ServerReflectionServer<impl ServerReflection>, InfraError> {
    let r = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(descriptor)
        .build_v1()
        .map_err(|e| InfraError::Other(e.to_string()))?;
    Ok(r)
}

pub async fn init_signal() {
    #[cfg(unix)]
    {
        let mut sigterm = signal(SignalKind::terminate()).expect("listen SIGTERM failed");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = sigterm.recv() => {},
        }
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await.expect("listen Ctrl+C failed");
    }
    tracing::info!("[SHUTDOWN]");
}
