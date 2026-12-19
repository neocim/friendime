use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    application::{common::interactor::Interactor, dto::room::RoomCreated},
    domain::{
        common::errors::{AppError, room::RoomAlreadyExists},
        entities::room::Room,
        repositories::room::{ActiveRoomRepository, RoomRepository},
    },
};

pub struct CreateRoom {
    temporary: bool,
    room: Room,
}

pub struct CreateRoomHandler {
    room_repo: Arc<Box<dyn RoomRepository>>,
    aroom_repo: Arc<Box<dyn ActiveRoomRepository>>,
}

#[async_trait]
impl Interactor<CreateRoom> for CreateRoomHandler {
    type Output = RoomCreated;
    type Err = AppError<RoomAlreadyExists>;

    async fn execute(self, input: CreateRoom) -> Result<Self::Output, Self::Err> {
        if !input.temporary {
            self.room_repo.create(&input.room).await?;
        }
        self.aroom_repo.create(&input.room).await?;

        Ok(RoomCreated { id: input.room.id })
    }
}
