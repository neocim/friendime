use async_trait::async_trait;

use crate::{
    application::{
        common::interactor::Interactor, dto::room::RoomCreated, errors::room::CreateRoomError,
    },
    domain::common::errors::AppError,
};

pub struct CreateRoom {
    temporary: bool,
}

pub struct CreateRoomHandler {}

#[async_trait]
impl Interactor<CreateRoom> for CreateRoomHandler {
    type Output = RoomCreated;
    type Err = AppError<CreateRoomError>;

    async fn execute(self, input: CreateRoom) -> Result<Self::Output, Self::Err> {
        todo!()
    }
}
