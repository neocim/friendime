use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize, Clone, Copy)]
pub struct UserId(pub Uuid);

#[derive(Debug, Serialize)]
pub struct User {
    pub id: UserId,
}

impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
