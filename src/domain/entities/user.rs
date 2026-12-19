use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct UserId(Uuid);

#[derive(Debug, Serialize)]
pub struct User {
    id: UserId,
}

impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
