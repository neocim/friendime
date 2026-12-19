use crate::domain::{
    common::errors::{AppError, room::RoomAlreadyExists},
    entities::room::Room,
    repositories::room::RoomRepository,
};
use crate::infrastructure::database::models::room::ActiveModel as RoomModel;
use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ConnectionTrait, Set, SqlErr};

pub struct SeaOrmRoomRepository<'a, Conn> {
    conn: &'a Conn,
}

impl<'a, Conn> SeaOrmRoomRepository<'a, Conn> {
    pub const fn new(conn: &'a Conn) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl<Conn: ConnectionTrait> RoomRepository for SeaOrmRoomRepository<'_, Conn> {
    async fn create(
        &self,
        Room {
            id,
            owner_id,
            playback_state,
            created_at,
        }: &Room,
    ) -> Result<(), AppError<RoomAlreadyExists>> {
        let active = RoomModel {
            id: Set(id.0),
            owner_id: Set(owner_id.0),
            playback_state: Set(playback_state
                .as_ref()
                .map(|s| serde_json::to_value(s).unwrap())),
            created_at: Set(*created_at),
        };

        active
            .insert(self.conn) // self.conn: &Conn
            .await
            .map(|_| ())
            .map_err(|e| match e.sql_err() {
                Some(SqlErr::UniqueConstraintViolation(_)) => {
                    AppError::Expected(RoomAlreadyExists::new(*id))
                }
                _ => AppError::Unexpected(e.into()),
            })
    }
}
