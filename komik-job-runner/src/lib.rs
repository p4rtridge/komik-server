#![allow(clippy::used_underscore_binding)]
use eyre::Result;
use komik_job::{job::Job, Context, Runnable, RunnerContext, TaskId, WorkerContext};
use komik_uuid::Uuid;

#[must_use]
pub fn worker_name() -> String {
    Uuid::new_v4().to_string()
}

/// Initializes the worker context for the job runner.
///
/// # Errors
///
/// This function returns an error if the context initialization fails.
pub fn init_worker_context() -> Result<Context> {
    Ok(Context::builder().build())
}

/// The main job handler function that dispatches jobs to their respective handlers.
///
/// # Errors
///
/// This function returns an error if the job handler fails.
#[tracing::instrument(
    skip_all,
    fields(
        worker_id = %_worker_ctx.id(),
        task_id = %_task_id
    ),
    name = "job_handler"
)]
pub async fn handler(
    job: Job,
    ctx: RunnerContext,
    _worker_ctx: WorkerContext,
    _task_id: TaskId,
) -> Result<()> {
    tracing::info!("handling job: {:?}", job);
    match job {
        Job::SendConfirmationMail(mail) => mail
            .handle(ctx)
            .await
            .map_err(|err| eyre::eyre!("Job handler error: {err:?}")),
    }
}
