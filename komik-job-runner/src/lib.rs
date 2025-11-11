use crate::state::{Service, ServiceInner};
use komik_anyway::Result;
use komik_email::Mailing;
use komik_job::worker::{RunnerContext, TaskContext};
use komik_service::job::Job;
use komik_service::mail::MailService;
use komik_uuid::Uuid;

pub mod handler;
pub mod state;

pub trait Runnable {
    type Context: Clone + Send + Sync + 'static;

    fn handle(
        &self,
        ctx: Self::Context,
        task_ctx: TaskContext,
    ) -> impl Future<Output = Result<()>> + Send;
}

#[must_use]
pub fn worker_name() -> String {
    Uuid::new_v4().to_string()
}

/// Initializes the worker context for the job runner.
///
/// # Errors
///
/// This function returns an error if the context initialization fails.
pub fn init_service(mailing: Mailing) -> Result<Service> {
    let mail_service = MailService::builder().mailing(mailing).build();

    Ok(ServiceInner {
        mail_service,
    }.into())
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
pub async fn handler(job: Job, ctx: RunnerContext<Service>, task_ctx: TaskContext) -> Result<()> {
    match job {
        Job::SendConfirmationMail(mail) => mail.handle(ctx, task_ctx).await,
    }
}
