mod config;
mod handler;
mod repo;
mod service;

use config::AppConfig;
use handler::AppGrpc;
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::user::v1::user_service_server::UserServiceServer;
use lib::util::{new_logging, new_refl, shutdown_signal};
use repo::{ArcRepo, PgUserRepo};
use service::AppService;
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?; // dev only

    let c = AppConfig::new()?;
    let p = init_pg_pool(&c.database_url, 5).await?;
    let r: ArcRepo = Arc::new(PgUserRepo::new(p));
    let s = Arc::new(AppService::new(r));

    let app = AppGrpc::new(s);
    info!("[OK] USER: http://{}", c.server_addr);

    tonic::transport::Server::builder()
        .add_service(refl)
        .add_service(UserServiceServer::new(app))
        .serve_with_shutdown(c.server_addr, shutdown_signal())
        .await?;
    Ok(())
}
