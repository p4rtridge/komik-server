use crate::{state::Service, Runnable};
use komik_anyway::Result;
use komik_job::{job::mailer::SendConfirmationMail, RunnerContext, TaskContext};

impl Runnable for SendConfirmationMail {
    type Context = RunnerContext<Service>;

    #[tracing::instrument(skip_all, name = "SendConfirmationMail::handler")]
    async fn handle(&self, _ctx: Self::Context, _task_ctx: TaskContext) -> Result<()> {
        tracing::info!("Hello world");

        Ok(())
    }
}
