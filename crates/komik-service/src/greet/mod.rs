#[komik_derive::komik_service]
pub struct GreetService {}

impl GreetService {
    #[allow(clippy::missing_panics_doc)]
    #[tracing::instrument(skip(self))]
    pub async fn get_greeter(&self) {
        tracing::info!("Greeter called");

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
    }
}
