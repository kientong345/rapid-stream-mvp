use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::dto::{BroadcasterIdentifier, RequestIdentifier};
use crate::model::event::RoomEvent;
use crate::model::room::RoomCode;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateRoomRequest {
    pub nickname: String,
    pub capacity: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateRoomResponse {
    pub room_code: String,
    pub participant_id: u32,
    pub lk_token: String,
    pub lk_url: String,
}

impl IntoResponse for CreateRoomResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JoinRoomRequest {
    pub room_code: String,
    pub nickname: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JoinRoomResponse {
    pub participant_id: u32,
    pub lk_token: String,
    pub lk_url: String,
}

impl IntoResponse for JoinRoomResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRoomRequest {
    pub id: RequestIdentifier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRoomResponse {
    pub is_leaved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseRoomRequest {
    pub id: RequestIdentifier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseRoomResponse {
    pub is_closed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinRoomBroadcast {
    pub id: BroadcasterIdentifier,
}

impl JoinRoomBroadcast {
    pub fn bind(self, room_code: RoomCode) -> RoomEvent {
        RoomEvent::Join(room_code, self.id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRoomBroadcast {
    pub id: BroadcasterIdentifier,
}

impl LeaveRoomBroadcast {
    pub fn bind(self, room_code: RoomCode) -> RoomEvent {
        RoomEvent::Leave(room_code, self.id)
    }
}
