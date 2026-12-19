use crate::into_unexpected;

#[derive(Debug, thiserror::Error)]
#[error("Begin transaction error: {message}")]
pub struct BeginTxError {
    message: String,
}

impl BeginTxError {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Commit transaction error: {message}")]
pub struct CommitTxError {
    message: String,
}

impl CommitTxError {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Rollback transaction error: {message}")]
pub struct RollbackTxError {
    message: String,
}

impl RollbackTxError {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

into_unexpected! {
    BeginTxError,
    CommitTxError,
    RollbackTxError,
}
