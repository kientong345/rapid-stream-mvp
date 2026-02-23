use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::model::participant::ParticipantId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomCode(String);

impl RoomCode {
    pub fn parse(code: &str) -> Self {
        Self(code[..6].to_string())
    }
}

impl ToString for RoomCode {
    fn to_string(&self) -> String {
        self.0.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub code: RoomCode,
    pub capacity: u32,
    pub created_at: DateTime<Utc>,
    pub latest_pid: ParticipantId, // used to allocate player id
}
