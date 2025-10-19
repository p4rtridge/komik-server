use crate::service;
use axum::extract::State;

pub async fn get(State(service): State<service::greet::GreetService>) -> &'static str {
    service.greeter();

    "hello world"
}
