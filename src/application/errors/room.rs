#[derive(Debug, thiserror::Error)]
pub enum CreateRoomError {
    #[error("UserAlreadyExists")]
    UserAlreadyExists,
}
