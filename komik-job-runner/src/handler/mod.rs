use komik_job::worker::{RunnerContext, TaskContext};
use komik_service::job::Job;
use crate::state::Service;

pub mod mailer;

pub trait Runnable {
    type Context: Clone + Send + Sync + 'static;

    fn handle(
        self,
        ctx: Self::Context,
        task_ctx: TaskContext,
    ) -> impl Future<Output = komik_anyway::Result<()>> + Send;
}

/// The main job handler function that dispatches jobs to their respective handlers.
///
/// # Errors
///
/// This function returns an error if the job handler fails.
#[tracing::instrument(
    skip_all,
    fields(
        worker_id = %task_ctx.worker_id,
        task_id = %task_ctx.task_id
    ),
    name = "job_handler"
)]
pub async fn handler(job: Job, ctx: RunnerContext<Service>, task_ctx: TaskContext) -> komik_anyway::Result<()> {
    match job {
        Job::SendConfirmationMail(mail) => mail.handle(ctx, task_ctx).await,
    }
}