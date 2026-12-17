use uuid::Uuid;

#[derive(Debug)]
pub struct UserId(Uuid);

#[derive(Debug)]
pub struct User {
    id: UserId,
}
