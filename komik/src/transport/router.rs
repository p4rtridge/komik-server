use super::handler;
use crate::state::Service;
use axum::{routing, Router};
use tower_http::cors::CorsLayer;

pub fn create(service: Service) -> Router {
    let router = Router::new().nest(
        "/auth",
        Router::new()
            .route("/sign-up", routing::post(handler::auth::sign_up))
            .route("/sign-in", routing::post(handler::auth::sign_in))
            .route("/confirm", routing::get(handler::auth::confirm))
            .route("/test", routing::get(handler::auth::test_fn)),
    );

    router.layer(CorsLayer::permissive()).with_state(service)
}
