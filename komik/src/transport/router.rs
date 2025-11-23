use super::handler;
use crate::state::Service;
use crate::transport::middleware;
use axum::http::{
    header, {HeaderValue, Method},
};
use axum::{routing, Router};
use tower_http::cors::CorsLayer;

pub fn create(service: Service) -> Router {
    let router = Router::new()
        .nest(
            "/auth",
            Router::new()
                .route("/sign-up", routing::post(handler::auth::sign_up))
                .route("/sign-in", routing::post(handler::auth::sign_in))
                .route("/confirm", routing::get(handler::auth::confirm))
                .route("/sign-out", routing::post(handler::auth::sign_out)),
        )
        .nest(
            "/user",
            Router::new().route("/profile", routing::get(handler::user::profile)),
        );

    router
        .layer(middleware::header::PropagateHeaderLayer::new([header::CACHE_CONTROL, header::CACHE_STATUS]))
        .layer(
            CorsLayer::new()
                // TODO: Update allowed origin for production
                .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
                .allow_credentials(true)
                // TODO: Update allowed headers and methods as needed
                .allow_headers([
                    header::CONTENT_TYPE,
                    header::CACHE_CONTROL,
                    header::CACHE_STATUS,
                ])
                .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::PUT]),
        )
        .with_state(service)
}
