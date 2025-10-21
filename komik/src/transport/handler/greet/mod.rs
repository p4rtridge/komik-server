use crate::service;
use axum::extract::State;
use tracing::instrument;

#[instrument(skip(service))]
pub async fn get(State(service): State<service::greet::GreetService>) -> &'static str {
    service.greeter();

    komik_blocking::cpu(|| {
        // Simulate some CPU work
        let mut sum = 0;
        for i in 0..1_000 {
            sum += i;
        }
        tracing::info!("CPU work done, sum: {}", sum);
    })
    .await
    .unwrap();

    "hello world"
}
