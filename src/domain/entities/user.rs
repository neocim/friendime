use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct UserId(Uuid);

#[derive(Debug, Serialize)]
pub struct User {
    id: UserId,
}
