use uuid::Uuid;

#[derive(Debug)]
pub struct RoomId(Uuid);

#[derive(Debug)]
pub struct Room {
    id: RoomId,
}
