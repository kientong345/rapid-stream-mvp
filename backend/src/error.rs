use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use crate::infrastructure::{livekit, redis_cache};

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Room not found")]
    RoomNotFound,
    #[error("Room full")]
    RoomFull,
    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<redis_cache::CacheError> for AppError {
    fn from(value: redis_cache::CacheError) -> Self {
        AppError::Internal(value.to_string())
    }
}

impl From<livekit::LiveKitError> for AppError {
    fn from(value: livekit::LiveKitError) -> Self {
        AppError::Internal(value.to_string())
    }
}

impl AppError {
    pub fn get_status_code(&self) -> (StatusCode, String) {
        match self {
            AppError::RoomNotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::RoomFull => (StatusCode::FORBIDDEN, self.to_string()),
            AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status_code, message) = self.get_status_code();

        eprintln!("Code: {} - Error: {}", status_code, message);

        let client_message = match self {
            AppError::RoomNotFound => "Room not found",
            AppError::RoomFull => "Room full",
            AppError::Internal(_) => "Internal error",
        };

        (status_code, client_message).into_response()
    }
}
