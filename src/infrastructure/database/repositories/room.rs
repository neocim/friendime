use crate::domain::{
    common::errors::{AppError, room::RoomAlreadyExists},
    entities::room::{Room, RoomId},
    repositories::room::{ActiveRoomRepository, RoomRepository},
};
use crate::infrastructure::database::models::room::ActiveModel as RoomModel;
use async_trait::async_trait;
use redis::{AsyncTypedCommands as _, aio::ConnectionManager};
use sea_orm::{ActiveModelTrait, ConnectionTrait, Set, SqlErr};

const TTL_SECS: i64 = 3600;

pub struct SeaOrmRoomRepository<'a, Conn> {
    conn: &'a Conn,
}

pub struct RedisActiveRoomRepository<'a, Conn> {
    conn: &'a Conn,
}

impl<'a, Conn> SeaOrmRoomRepository<'a, Conn> {
    pub const fn new(conn: &'a Conn) -> Self {
        Self { conn }
    }
}

impl<'a, Conn> RedisActiveRoomRepository<'a, Conn> {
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

impl<Conn> RedisActiveRoomRepository<'_, Conn> {
    fn marker_key(&self, id: RoomId) -> String {
        format!("room:{id}:exists")
    }

    fn meta_key(&self, id: RoomId) -> String {
        format!("room:{id}:meta")
    }

    fn playback_key(&self, id: RoomId) -> String {
        format!("room:{id}:playback")
    }

    fn members_key(&self, id: RoomId) -> String {
        format!("room:{id}:members")
    }
}

#[async_trait]
impl ActiveRoomRepository for RedisActiveRoomRepository<'_, ConnectionManager> {
    async fn create(&self, room: &Room) -> Result<(), AppError<RoomAlreadyExists>> {
        let id = room.id;
        let meta_key = self.meta_key(id);
        let playback_key = self.playback_key(id);
        let marker_key = self.marker_key(id);
        let members_key = self.members_key(id);

        let created: bool = self
            .conn
            .clone()
            .set_nx(marker_key, "1")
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
            .expire(members_key, TTL_SECS)
            .ignore();

        pipe.query_async::<()>(&mut (self.conn.clone()))
            .await
            .map_err(|e| AppError::Unexpected(e.into()))?;

        Ok(())
    }
}
