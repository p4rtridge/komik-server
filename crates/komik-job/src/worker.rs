use crate::init_storage;
use apalis::prelude::{Context, Data, TaskId, Worker, WorkerBuilder, WorkerFactoryFn};
use komik_config::database::Config as DatabaseConfig;
use serde::{de::DeserializeOwned, Serialize};
use std::marker::PhantomData;

pub type RunnerContext<T> = Data<T>;

#[derive(Debug)]
pub struct TaskContext {
    pub task_id: String,
    pub worker_id: String,
}

#[derive(typed_builder::TypedBuilder)]
pub struct TaskWorker<'a, Ctx, Job>
where
    Ctx: Clone + Send + 'static,
{
    name: String,
    ctx: Ctx,
    db_cfg: &'a DatabaseConfig,
    #[builder(default)]
    _marker: PhantomData<Job>,
}

impl<Ctx, Job> TaskWorker<'_, Ctx, Job>
where
    Ctx: Clone + Send + Sync + 'static,
    Job: Send + Sync + Unpin + 'static,
    Job: DeserializeOwned + Serialize,
{
    /// Starts the worker to process tasks from the queue
    ///
    /// # Errors
    ///
    /// This function will return an error if the worker fails to start
    pub async fn start<F, Fut>(self, callback: F) -> komik_anyway::Result<()>
    where
        Fut: Future<Output = komik_anyway::Result<()>> + Send + 'static,
        F: Fn(Job, RunnerContext<Ctx>, TaskContext) -> Fut + Send + 'static,
    {
        let storage = init_storage(self.db_cfg).await?;

        WorkerBuilder::new(self.name)
            .data(self.ctx)
            .backend(storage)
            .build_fn(
                move |job: Job,
                      runner_ctx: RunnerContext<Ctx>,
                      worker_ctx: Worker<Context>,
                      task_id: TaskId| {
                    let task_ctx = TaskContext {
                        task_id: task_id.to_string(),
                        worker_id: worker_ctx.id().to_string(),
                    };

                    callback(job, runner_ctx, task_ctx)
                },
            )
            .run()
            .await;

        Ok(())
    }
}
