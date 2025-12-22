mod config;
mod handler;
mod service;
mod state;

use axum::routing::{get, post};
use handler::*;
use lib::errors::InfraError;
use lib::util::{new_logging, shutdown_signal};
use state::AppState;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let st = AppState::init().await?;

    let app = axum::Router::new()
        .route("/auth", get(async || "im good."))
        .route("/auth/login", get(h_login))
        .route("/auth/callback", get(h_callback))
        .route("/auth/pk", get(h_public_key))
        .route("/auth/rm", post(h_clear_cookie))
        .with_state(st.clone());

    let tcp = tokio::net::TcpListener::bind(st.c.server_addr.clone()).await?;
    info!("[OK] AUTH: http://{}", st.c.server_addr);
    axum::serve(tcp, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
