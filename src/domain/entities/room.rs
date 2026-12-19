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
    room_id: RoomId,
    owner_id: UserId,
    playback_state: PlaybackState,
    created_at: UtcDateTime,
}

#[derive(Debug, Serialize)]
pub struct PlaybackState {
    video_id: VideoUri,
}

#[derive(Debug, Serialize)]
pub struct ActiveRoom {
    room_id: RoomId,
    owner_id: UserId,
    playback_state: PlaybackState,
    members: HashMap<UserId, RoomMember>,
    created_at: UtcDateTime,
}

#[derive(Debug, Serialize)]
pub struct RoomMember {
    user_id: UserId,
}
