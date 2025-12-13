use crate::errors::InfraError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;
use tonic::Status;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error(transparent)]
    Infra(#[from] InfraError),

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("resource already exists: {0}")]
    AlreadyExists(String),

    #[error("permission denied")]
    PermissionDenied,

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("cannot: {0}")]
    BadRequest(String),

    #[error("Unknown error")]
    Unknown,
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let status = match self {
            ServiceError::NotFound(_) => StatusCode::NOT_FOUND,
            ServiceError::AlreadyExists(_) => StatusCode::CONFLICT,
            ServiceError::PermissionDenied => StatusCode::FORBIDDEN,
            ServiceError::InvalidArgument(_) => StatusCode::BAD_REQUEST,
            ServiceError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ServiceError::Infra(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ServiceError::Unknown => StatusCode::INTERNAL_SERVER_ERROR,
        };
        status.into_response()
    }
}

impl From<tonic::Status> for ServiceError {
    fn from(s: tonic::Status) -> Self {
        use tonic::Code;

        match s.code() {
            Code::NotFound => ServiceError::NotFound(s.message().to_string()),
            Code::AlreadyExists => ServiceError::AlreadyExists(s.message().to_string()),
            Code::PermissionDenied => ServiceError::PermissionDenied,
            Code::InvalidArgument => ServiceError::InvalidArgument(s.message().to_string()),
            _ => ServiceError::Unknown,
        }
    }
}

impl From<ServiceError> for Status {
    fn from(e: ServiceError) -> Self {
        match e {
            ServiceError::NotFound(msg) => Status::not_found(msg),
            ServiceError::AlreadyExists(msg) => Status::already_exists(msg),
            ServiceError::PermissionDenied => Status::permission_denied("permission denied"),
            ServiceError::InvalidArgument(msg) => Status::invalid_argument(msg),
            ServiceError::BadRequest(msg) => Status::invalid_argument(msg),
            _ => Status::internal("internal server error"),
        }
    }
}
