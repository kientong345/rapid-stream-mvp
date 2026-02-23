use axum::{Router, routing::get};

pub mod rest_routes;
pub mod ws_routes;

pub fn create_default_route() -> Router {
    Router::new().route("/", get(|| async { "Hello from rapid-stream!" }))
}

pub fn create_health_check_route() -> Router {
    Router::new().route("/health", get(|| async { "OK" }))
}
