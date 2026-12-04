use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("the workspace path does not exist: {0}")]
    WorkspaceNotFound(String),
    #[error("the archive is invalid: {0}")]
    InvalidArchive(String),
    #[error("the destination command failed: {0}")]
    Destination(String),
}
