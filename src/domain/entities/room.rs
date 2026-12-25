use std::collections::HashMap;

use serde::Serialize;
use time::PrimitiveDateTime;
use uuid::Uuid;

use crate::domain::entities::user::UserId;

#[derive(Debug, Serialize, Clone, Copy)]
pub struct RoomId(pub Uuid);

#[derive(Debug, Serialize)]
pub struct VideoUri(pub String);

#[derive(Debug, Serialize)]
pub struct Room {
    pub id: RoomId,
    pub owner_id: UserId,
    pub playback_state: Option<PlaybackState>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct PlaybackState {
    pub video_uri: VideoUri,
}

#[derive(Debug, Serialize)]
pub struct ActiveRoom {
    id: RoomId,
    owner_id: UserId,
    playback_state: Option<PlaybackState>,
    members: HashMap<UserId, RoomMember>,
    created_at: PrimitiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct RoomMember {
    user_id: UserId,
}

impl std::fmt::Display for RoomId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for VideoUri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
