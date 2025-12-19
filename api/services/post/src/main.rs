mod config;
mod handler;
mod repo;
mod service;

use config::AppConfig;
use handler::PostGrpc;
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::post::v1::post_service_server::PostServiceServer;
use lib::util::{new_logging, new_refl, shutdown_signal};
use repo::{ArcPostRepo, PgRepo};
use service::PostSvc;
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?; // dev only
    let c = AppConfig::new()?;
    let p = init_pg_pool(&c.database_url, 5).await?;

    let post_repo: ArcPostRepo = Arc::new(PgRepo::new(p));
    let post_svc = Arc::new(PostSvc::new(post_repo));
    let post = PostGrpc::new(post_svc);

    info!("[OK] POST: http://{}", c.server_addr);
    tonic::transport::Server::builder()
        .add_service(refl)
        .add_service(PostServiceServer::new(post))
        .serve_with_shutdown(c.server_addr, shutdown_signal())
        .await?;
    Ok(())
}
