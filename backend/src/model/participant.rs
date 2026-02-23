use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type ParticipantId = u32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParticipantRole {
    Owner,
    Admin,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    pub id: ParticipantId,
    pub nickname: String,
    pub role: ParticipantRole,
    pub is_on_room: bool,
    pub joined_at: DateTime<Utc>,
}
