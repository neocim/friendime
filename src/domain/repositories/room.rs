use async_trait::async_trait;

use crate::domain::{
    common::errors::{AppError, room::RoomAlreadyExists},
    entities::room::Room,
};

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn create(&self, room: &Room) -> Result<(), AppError<RoomAlreadyExists>>;
}

#[async_trait]
pub trait ActiveRoomRepository: Send + Sync {
    async fn create(&mut self, room: &Room) -> Result<(), AppError<RoomAlreadyExists>>;
}
