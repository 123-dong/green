mod config;
mod grpc;
mod handler;
mod service;
mod state;

use axum::routing::{get, post};
use axum::{Router, middleware};
use handler::*;
use lib::errors::InfraError;
use lib::util::{init_signal, new_logging};
use state::AppState;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let s = AppState::init().await?;

    let public = Router::new()
        .route("/api", get(|| async { "im good." }))
        .route("/api/login", get(h_login_proxy))
        .route("/api/logout", post(h_logout));

    let protected = Router::new()
        .route("/api/me", get(h_me))
        .route("/api/feed", get(h_feed))
        .layer(middleware::from_fn_with_state(s.clone(), h_jwt_middleware));

    let app = Router::new()
        .merge(public)
        .merge(protected)
        .with_state(s.clone());

    info!("[OK] GATEWAY: http://{}", s.c.server_addr);
    let tcp = tokio::net::TcpListener::bind(s.c.server_addr.clone()).await?;
    axum::serve(tcp, app)
        .with_graceful_shutdown(init_signal())
        .await?;
    Ok(())
}
