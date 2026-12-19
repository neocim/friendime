use std::collections::HashMap;

use serde::Serialize;
use time::UtcDateTime;
use uuid::Uuid;

use crate::domain::entities::user::UserId;

#[derive(Debug, Serialize)]
pub struct RoomId(Uuid);

#[derive(Debug, Serialize)]
pub struct VideoUri(String);

#[derive(Debug, Serialize)]
pub struct Room {
    pub id: RoomId,
    pub owner_id: UserId,
    pub playback_state: Option<PlaybackState>,
    pub created_at: UtcDateTime,
}

#[derive(Debug, Serialize)]
pub struct PlaybackState {
    video_id: VideoUri,
}

#[derive(Debug, Serialize)]
pub struct ActiveRoom {
    id: RoomId,
    owner_id: UserId,
    playback_state: Option<PlaybackState>,
    members: HashMap<UserId, RoomMember>,
    created_at: UtcDateTime,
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
