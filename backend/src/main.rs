use rapid_stream::configuration::Configuration;
use rapid_stream::infrastructure::redis_cache::RedisDb;
use rapid_stream::services::broadcast_service::BroadcastService;
use rapid_stream::services::chat_service::ChatService;
use rapid_stream::services::room_service::RoomService;
use rapid_stream::services::roomcode_generator_service::RoomCodeGeneratorService;
use rapid_stream::{AppState, create_app};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // dotenvy::dotenv().ok();

    // Load configuration
    let config = Configuration::get();

    // Start server
    let address = SocketAddr::from(([0, 0, 0, 0], config.port));

    let listener = TcpListener::bind(address)
        .await
        .expect("cannot bind address");

    // Initialize application state
    let redis_db = RedisDb::init(&config.redis_url);
    let broadcast_service = BroadcastService::new();
    let code_generator = RoomCodeGeneratorService::new(redis_db.clone());
    let room_service = RoomService::new(redis_db.clone());
    let chat_service = ChatService::new(redis_db.clone());

    let app_state = Arc::new(AppState {
        config,
        redis_db,
        broadcast_service,
        room_service,
        chat_service,
        code_generator,
    });

    // cors
    let cors_layer = CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any);

    // Create app
    let app = create_app(app_state).await.layer(cors_layer);

    // Serve app
    axum::serve(listener, app)
        .await
        .expect("cannot serving app");

    Ok(())
}
