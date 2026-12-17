use crate::{
    application::{
        common::interactor::Interactor, dto::room::RoomCreated, errors::room::CreateRoomError,
    },
    domain::errors::common::AppError,
};

pub struct CreateRoom {
    temporary: bool,
}

pub struct CreateRoomHandler {}

impl Interactor<CreateRoom> for CreateRoomHandler {
    type Output = RoomCreated;
    type Err = AppError<CreateRoomError>;

    async fn execute(self, input: CreateRoom) -> Result<Self::Output, Self::Err> {
        todo!()
    }
}
