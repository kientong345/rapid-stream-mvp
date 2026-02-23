use serde::{Deserialize, Serialize};

use crate::model::{participant::ParticipantId, room::RoomCode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RoomEvent {
    Join(RoomCode, ParticipantId),
    Leave(RoomCode, ParticipantId),
    PostMessage(RoomCode, ParticipantId, String),
}
