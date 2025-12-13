mod config;
mod handler;
mod repository;
mod service;
mod state;

use handler::AppService;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::post::v1::post_service_server::PostServiceServer;
use lib::util::{new_logging, new_refl, shutdown_signal};
use state::AppState;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?;
    let st = AppState::init().await?;
    let post_service = AppService::new(st.clone());

    info!("[OK] Post service: http://{}", st.cf.server_addr);
    tonic::transport::Server::builder()
        .add_service(refl)
        .add_service(PostServiceServer::new(post_service))
        .serve_with_shutdown(st.cf.server_addr, shutdown_signal())
        .await?;
    Ok(())
}
