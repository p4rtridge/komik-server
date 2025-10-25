use axum::extract::State;

#[tracing::instrument(skip(service), name = "greet_handler_get")]
pub async fn get(State(service): State<komik_service::greet::GreetService>) -> &'static str {
    let _ = service.get_greeter().await;

    "hello world"
}
