mod infra_error;
mod service_error;

pub use infra_error::InfraError;
pub use service_error::ServiceError;

// use thiserror::Error;
// #[derive(Error, Debug)]
// pub enum AppError {
//     #[error(transparent)]
//     Service(#[from] ServiceError),

//     #[error(transparent)]
//     TonicStatus(#[from] tonic::Status),
//     #[error(transparent)]
//     AxumIo(#[from] std::io::Error),

//     #[error("Other: {0}")]
//     Unknown(String),
// }
