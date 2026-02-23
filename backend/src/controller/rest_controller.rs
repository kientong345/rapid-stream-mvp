use std::sync::Arc;

use crate::AppState;
use crate::dto::room_dto::{
    CreateRoomRequest, CreateRoomResponse, JoinRoomRequest, JoinRoomResponse,
};
use crate::error::AppError;
use axum::Json;
use axum::extract::State;

pub async fn create_room(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateRoomRequest>,
) -> Result<CreateRoomResponse, AppError> {
    let lk_api_key = state.config.livekit_api_key.clone();
    let lk_api_secret = state.config.livekit_api_secret.clone();
    let lk_url = state.config.livekit_url.clone();

    Ok(state
        .room_service
        .create_room(
            payload,
            &state.code_generator,
            &lk_api_key,
            &lk_api_secret,
            &lk_url,
        )
        .await?)
}

pub async fn join_room(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<JoinRoomRequest>,
) -> Result<JoinRoomResponse, AppError> {
    let lk_api_key = state.config.livekit_api_key.clone();
    let lk_api_secret = state.config.livekit_api_secret.clone();
    let lk_url = state.config.livekit_url.clone();

    Ok(state
        .room_service
        .join_room(payload, &lk_api_key, &lk_api_secret, &lk_url)
        .await?)
}
