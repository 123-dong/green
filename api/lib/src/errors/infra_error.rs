use thiserror::Error;

#[derive(Error, Debug)]
pub enum InfraError {
    // I. DATA & STORAGE
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Redis(#[from] redis::RedisError),

    // II. NETWORKING & TRANSPORT
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    Reflection(#[from] tonic_reflection::server::Error),
    #[error(transparent)]
    NetParse(#[from] std::net::AddrParseError),
    #[error(transparent)]
    TonicTransport(#[from] tonic::transport::Error),

    // III. SECURITY & IDENTITY
    #[error(transparent)]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error(transparent)]
    Uuid(#[from] uuid::Error),
    #[error(transparent)]
    OidcUrl(#[from] openidconnect::url::ParseError),
    #[error(transparent)]
    AxumUri(#[from] axum::http::uri::InvalidUri),

    // IV. CONFIGURATION & SYSTEM
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Env(#[from] dotenvy::Error),

    // V. UNKNOWN/FALLBACK
    #[error("Other: {0}")]
    Other(String),
    #[error("gRPC status error")]
    Grpc,
}

impl From<tonic::Status> for InfraError {
    fn from(e: tonic::Status) -> Self {
        tracing::error!("grpc status: {}", e);
        InfraError::Grpc
    }
}
