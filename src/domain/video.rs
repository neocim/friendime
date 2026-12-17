use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct VideoId(Uuid);

#[derive(Debug, Serialize)]
pub struct Video {
    id: VideoId,
}
