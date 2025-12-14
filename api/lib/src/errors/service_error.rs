use crate::errors::InfraError;
use axum::http::StatusCode;
use thiserror::Error;
use tonic::Status;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error(transparent)]
    Infra(#[from] InfraError),
    #[error("unknown error")]
    Unknown,
    #[error("permission denied")]
    Forbidden,

    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    Conflict(String),
    #[error("invalid argument: {0}")]
    BadRequest(String),
}

impl axum::response::IntoResponse for ServiceError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ServiceError::NotFound(_) => StatusCode::NOT_FOUND,
            ServiceError::Conflict(_) => StatusCode::CONFLICT,
            ServiceError::Forbidden => StatusCode::FORBIDDEN,
            ServiceError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ServiceError::Infra(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ServiceError::Unknown => StatusCode::SERVICE_UNAVAILABLE,
        };
        status.into_response()
    }
}
impl From<ServiceError> for Status {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::NotFound(msg) => Status::not_found(msg),
            ServiceError::Conflict(msg) => Status::already_exists(msg),
            ServiceError::Forbidden => Status::permission_denied("permission denied"),
            ServiceError::BadRequest(msg) => Status::invalid_argument(msg),
            ServiceError::Infra(_) | ServiceError::Unknown => {
                Status::internal("internal server error")
            }
        }
    }
}
