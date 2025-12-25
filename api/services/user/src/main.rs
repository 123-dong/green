mod config;
mod handler;
mod repo;
mod service;

use config::AppConfig;
use handler::{FollowGrpc, UserGrpc};
use lib::db::init_pg_pool;
use lib::errors::InfraError;
use lib::proto::DESCRIPTOR;
use lib::proto::user::v1::{follow_server::FollowServer, user_server::UserServer};
use lib::util::{new_logging, new_refl, shutdown_signal};
use repo::{ArcFollowR, ArcUserR, PgRepo};
use service::{FollowS, UserS};
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), InfraError> {
    new_logging();
    let refl = new_refl(DESCRIPTOR)?; // dev only
    let c = AppConfig::new()?;
    let p = init_pg_pool(&c.database_url, 5).await?;

    let user_repo: ArcUserR = Arc::new(PgRepo::new(p.clone()));
    let user_svc = Arc::new(UserS::new(user_repo));
    let user = UserGrpc::new(user_svc);

    let follow_repo: ArcFollowR = Arc::new(PgRepo::new(p));
    let follow_svc = Arc::new(FollowS::new(follow_repo));
    let follow = FollowGrpc::new(follow_svc);

    info!("[OK] USER & FOLLOW: http://{}", c.server_addr);
    tonic::transport::Server::builder()
        .add_service(UserServer::new(user))
        .add_service(FollowServer::new(follow))
        .add_service(refl)
        .serve_with_shutdown(c.server_addr, shutdown_signal())
        .await?;
    Ok(())
}
