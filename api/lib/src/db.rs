use crate::errors::InfraError;
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::time::Duration;

pub type DbPool = PgPool;
pub type RedisPool = ConnectionManager;

pub async fn init_pg_pool(url: &str, limit: u32) -> Result<DbPool, InfraError> {
    let p = sqlx::postgres::PgPoolOptions::new()
        .max_connections(limit)
        .idle_timeout(Some(Duration::from_secs(30)))
        .acquire_timeout(Duration::from_secs(10))
        .connect(url)
        .await?;
    Ok(p)
}

pub async fn init_redis_pool(url: &str) -> Result<RedisPool, InfraError> {
    let c = redis::Client::open(url)?;
    let p = ConnectionManager::new(c).await?;
    Ok(p)
}
