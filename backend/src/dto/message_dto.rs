use serde::{Deserialize, Serialize};

use crate::{
    dto::{BroadcasterIdentifier, RequestIdentifier},
    model::{event::RoomEvent, room::RoomCode},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMessageRequest {
    pub id: RequestIdentifier,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMessageBroadcast {
    pub id: BroadcasterIdentifier,
    pub message: String,
}

impl PostMessageBroadcast {
    pub fn bind(self, room_code: RoomCode) -> RoomEvent {
        RoomEvent::PostMessage(room_code, self.id, self.message)
    }
}
