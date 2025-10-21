use tracing::instrument;

#[komik_derive::komik_service]
pub struct GreetService {}

impl GreetService {
    #[instrument(skip(self))]
    pub fn greeter(&self) {
        tracing::info!("Greeter called");
    }
}