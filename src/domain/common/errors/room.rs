use crate::domain::entities::room::RoomId;

#[derive(Debug, thiserror::Error)]
#[error("Room `{id}` already exists")]
pub struct RoomAlreadyExists {
    id: RoomId,
}

impl RoomAlreadyExists {
    pub fn new(id: RoomId) -> Self {
        Self { id }
    }
}
