use std::sync::Arc;

use axum::{Router, routing::post};

use crate::AppState;
use crate::controller::rest_controller::{create_room, join_room};

pub fn create_room_route(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/v1/rooms", post(create_room))
        .route("/api/v1/rooms/join", post(join_room))
        .with_state(state)
}
