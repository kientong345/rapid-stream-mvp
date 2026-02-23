pub mod configuration;
pub mod controller;
pub mod dto;
pub mod error;
pub mod infrastructure;
pub mod model;
pub mod routes;
pub mod services;
pub mod utils;

use std::sync::Arc;

use axum::Router;

use crate::{
    configuration::Configuration,
    infrastructure::redis_cache::RedisDb,
    routes::{
        create_default_route, create_health_check_route, rest_routes::create_room_route,
        ws_routes::create_ws_routes,
    },
    services::{
        broadcast_service::BroadcastService, chat_service::ChatService, room_service::RoomService,
        roomcode_generator_service::RoomCodeGeneratorService,
    },
};

pub struct AppState {
    pub config: Configuration,
    pub redis_db: RedisDb,
    pub broadcast_service: BroadcastService,
    pub room_service: RoomService,
    pub chat_service: ChatService,
    pub code_generator: RoomCodeGeneratorService,
}

pub async fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(create_room_route(state.clone()))
        .merge(create_ws_routes(state.clone()))
        .merge(create_health_check_route())
        .merge(create_default_route())
}
