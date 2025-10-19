use super::handler;
use crate::state::Service;
use axum::routing;
use axum::Router;

pub fn create(service: Service) -> Router {
    Router::new()
        .route("/", routing::get(handler::greet::get))
        .with_state(service)
}
