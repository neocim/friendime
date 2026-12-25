use crate::domain::{
    common::errors::{AppError, room::RoomAlreadyExists},
    entities::room::Room,
    repositories::room::{ActiveRoomRepository, RoomRepository},
};
use crate::infrastructure::database::models::room::ActiveModel as RoomModel;
use async_trait::async_trait;
use redis::{AsyncTypedCommands as _, aio::ConnectionLike as RedisConnectionTrait};
use sea_orm::{ActiveModelTrait, ConnectionTrait, Set, SqlErr};

const TTL_SECS: i64 = 3600;

pub struct SeaOrmRoomRepository<'a, Conn> {
    conn: &'a Conn,
}

pub struct RedisActiveRoomRepository<'a, Conn> {
    conn: &'a mut Conn,
}

impl<'a, Conn> SeaOrmRoomRepository<'a, Conn> {
    pub const fn new(conn: &'a Conn) -> Self {
        Self { conn }
    }
}

impl<'a, Conn> RedisActiveRoomRepository<'a, Conn> {
    pub const fn new(conn: &'a mut Conn) -> Self {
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
        let model = RoomModel {
            id: Set(id.0),
            owner_id: Set(owner_id.0),
            playback_state: Set(playback_state
                .as_ref()
                .map(|s| serde_json::to_value(s).unwrap())),
            created_at: Set(*created_at),
        };

        model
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

#[async_trait]
impl<Conn: RedisConnectionTrait + Send + Sync> ActiveRoomRepository
    for RedisActiveRoomRepository<'_, Conn>
{
    async fn create(&mut self, room: &Room) -> Result<(), AppError<RoomAlreadyExists>> {
        let id = room.id.0;
        let marker_key = format!("room:{id}:exists");
        let meta_key = format!("room:{id}:meta");
        let playback_key = format!("room:{id}:playback");
        let members_key = format!("room:{id}:members");

        let created: bool = self
            .conn
            .set_nx(&marker_key, "1")
            .await
            .map_err(|e| AppError::Unexpected(e.into()))?;

        if !created {
            return Err(AppError::Expected(RoomAlreadyExists::new(room.id)));
        }

        let mut pipe = redis::pipe();
        pipe.atomic();

        pipe.hset(&meta_key, "owner_id", room.owner_id.0.to_string())
            .ignore()
            .hset(&meta_key, "created_at", room.created_at.to_string())
            .ignore();

        if let Some(playback) = &room.playback_state {
            pipe.hset(&playback_key, "video_uri", &playback.video_uri.0)
                .ignore();
        }

        pipe.expire(&playback_key, TTL_SECS)
            .ignore()
            .expire(&members_key, TTL_SECS)
            .ignore();

        pipe.query_async::<()>(self.conn)
            .await
            .map_err(|e| AppError::Unexpected(e.into()))?;

        Ok(())
    }
}
