use std::collections::HashMap;

use serde::Serialize;
use uuid::Uuid;

use crate::domain::{user::UserId, video::VideoId};

#[derive(Debug, Serialize)]
pub struct RoomId(Uuid);

#[derive(Debug, Serialize)]
pub struct Room {
    id: RoomId,
    host_id: UserId,
    members: HashMap<UserId, RoomMember>,
    state: RoomState,
}

#[derive(Debug, Serialize)]
pub struct RoomState {
    video_id: VideoId,
}

#[derive(Debug, Serialize)]
pub struct RoomMember {
    user_id: UserId,
}

impl Room {
    pub const fn new(
        id: RoomId,
        host_id: UserId,
        members: HashMap<UserId, RoomMember>,
        state: RoomState,
    ) -> Self {
        Self {
            id,
            host_id,
            members,
            state,
        }
    }
}
