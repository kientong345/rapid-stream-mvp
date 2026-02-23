use serde::{Deserialize, Serialize};

use crate::{
    dto::{message_dto::PostMessageRequest, room_dto::LeaveRoomRequest},
    model::{participant::ParticipantId, room::RoomCode},
};

pub mod message_dto;
pub mod room_dto;

pub type RequestIdentifier = (RoomCode, ParticipantId); // for ws requests
pub type BroadcasterIdentifier = ParticipantId; // for ws broadcast

pub const EID_LEAVEROOM: i32 = 1;
pub const EID_POSTMESSAGE: i32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", content = "data")]
pub enum WsRequest {
    #[serde(rename = "1")]
    LeaveRoom(LeaveRoomRequest),

    #[serde(rename = "2")]
    PostMessage(PostMessageRequest),
}
