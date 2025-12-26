mod config;
mod handler;
mod repo;
mod service;

use config::AppConfig;
use handler::PostGrpc;
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::post::v1::post_server::PostServer;
use lib::util::{new_logging, new_refl, init_signal};
use repo::{ArcPostR, PgRepo};
use service::PostS;
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?; // dev only
    let c = AppConfig::new()?;
    let p = init_pg_pool(&c.database_url, 5).await?;

    let post_r: ArcPostR = Arc::new(PgRepo::new(p));
    let post_s = Arc::new(PostS::new(post_r));
    let post = PostGrpc::new(post_s);

    info!("[OK] POST: http://{}", c.server_addr);
    tonic::transport::Server::builder()
        .add_service(PostServer::new(post))
        .add_service(refl)
        .serve_with_shutdown(c.server_addr, init_signal())
        .await?;
    Ok(())
}
