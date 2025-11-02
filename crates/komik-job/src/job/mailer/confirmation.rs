use crate::{Runnable, RunnerContext};
use komik_anyway::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct SendConfirmationMail;

impl Runnable for SendConfirmationMail {
    type Context = RunnerContext;
    type Error = Error;

    async fn handle(&self, _ctx: Self::Context) -> Result<(), Self::Error> {
        Ok(())
    }
}
