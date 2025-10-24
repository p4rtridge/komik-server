#[komik_derive::komik_service]
pub struct GreetService {}

impl GreetService {
    #[tracing::instrument(skip(self))]
    pub async fn get_greeter(&self) {
        tracing::info!("Greeter called");
    }
}
