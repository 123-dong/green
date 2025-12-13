mod config;
mod handler;
mod repository;
mod service;
mod state;

use handler::AppGrpc;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::user::v1::user_service_server::UserServiceServer;
use lib::util::{new_logging, new_refl, shutdown_signal};
use service::AppService;
use state::AppState;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?;
    let s = AppState::init().await?;

    let service = AppService::new(s.clone());
    let app = AppGrpc::new(service);

    info!("[OK] user service: http://{}", s.c.server_addr);
    tonic::transport::Server::builder()
        .add_service(refl)
        .add_service(UserServiceServer::new(app))
        .serve_with_shutdown(s.c.server_addr, shutdown_signal())
        .await?;

    Ok(())
}
