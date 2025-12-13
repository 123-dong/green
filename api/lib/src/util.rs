use crate::errors::InfraError;
use std::path::Path;
use time::{UtcOffset, macros::format_description};
use tokio::signal::unix::{SignalKind, signal};
use tonic_reflection::server::v1::{ServerReflection, ServerReflectionServer};
use tracing_subscriber::fmt::time::OffsetTime;

// offset +7
pub fn new_logging() {
    let fmt = format_description!("[year]-[month]-[day] [hour]:[minute]");
    let offset = UtcOffset::from_hms(7, 0, 0).unwrap();
    let timer = OffsetTime::new(offset, fmt);
    tracing_subscriber::fmt().with_timer(timer).init();
}

pub fn read_env<P: AsRef<Path>>(path: P, key: &str) -> Result<String, InfraError> {
    let dir = path.as_ref().join(".env");
    dotenvy::from_path(&dir)?;
    Ok(dotenvy::var(key)?)
}

pub fn read_from<P: AsRef<Path>>(path: P, name: &str) -> Result<Vec<u8>, InfraError> {
    let dir = path.as_ref().join(name);
    Ok(std::fs::read(&dir)?)
}

pub fn new_refl(
    descriptor: &[u8],
) -> Result<ServerReflectionServer<impl ServerReflection>, InfraError> {
    let r = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(descriptor)
        .build_v1()?;
    Ok(r)
}

pub async fn shutdown_signal() {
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
