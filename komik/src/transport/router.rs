use axum::Router;
use axum::routing;

pub fn create() -> Router {
    Router::new().route("/", routing::get(async || {"hello world"}))
}
