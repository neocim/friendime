use async_trait::async_trait;

use crate::application::database::errors::{BeginTxError, CommitTxError, RollbackTxError};

#[async_trait]
pub trait RoomTxManager: Send + Sync {
    async fn begin(&self) -> Result<Box<dyn RoomTransaction>, BeginTxError>;
}

#[async_trait]
pub trait RoomTransaction: Send {
    async fn commit(self: Box<Self>) -> Result<(), CommitTxError>;
    async fn rollback(self: Box<Self>) -> Result<(), RollbackTxError>;
}
