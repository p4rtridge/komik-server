use super::handler;
use crate::state::Service;
use axum::routing;
use axum::Router;

pub fn create(service: Service) -> Router {
    Router::new()
        .nest(
            "/auth",
            Router::new()
                .route("/sign-up", routing::post(handler::auth::sign_up))
                .route("/confirm", routing::get(handler::auth::confirm)),
        )
        .with_state(service)
}
