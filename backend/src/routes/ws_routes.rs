use std::sync::Arc;

use crate::{AppState, controller::ws_controller::ws_handler};
use axum::{Router, routing::get};

pub fn create_ws_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/ws/rooms/{:roomcode}/participants/{:pid}", get(ws_handler))
        .with_state(state)
}
