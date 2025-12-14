mod infra_error;
mod service_error;

pub use infra_error::InfraError;
pub use service_error::ServiceError;

// use thiserror::Error;
// #[derive(Error, Debug)]
// pub enum AppError {
//     #[error("Service error: {0}")]
//     Service(#[from] ServiceError),

//     #[error("Other application error: {0}")]
//     Other(String),
// }

// impl axum::response::IntoResponse for AppError {
//     fn into_response(self) -> axum::response::Response {
//         match self {
//             AppError::Service(e) => e.into_response(),
//             AppError::Other(msg) => {
//                 (axum::http::StatusCode::INTERNAL_SERVER_ERROR, msg).into_response()
//             }
//         }
//     }
// }

// impl From<AppError> for tonic::Status {
//     fn from(err: AppError) -> Self {
//         match err {
//             AppError::Service(e) => tonic::Status::from(e),
//             AppError::Other(msg) => tonic::Status::internal(msg),
//         }
//     }
// }
