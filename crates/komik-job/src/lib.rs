use std::marker::PhantomData;
use apalis::prelude::{Context, Data, Storage, TaskId, Worker, WorkerBuilder, WorkerFactoryFn};
use apalis_sql::{postgres::PostgresStorage, sqlx::PgPool};
use komik_anyway::Result;
use komik_config::database::Config as DatabaseConfig;
use serde::{de::DeserializeOwned, Serialize};
use tokio::sync::Mutex;
use triomphe::Arc;

pub type RunnerContext<T> = Data<T>;

#[derive(Debug)]
pub struct TaskContext {
    pub task_id: String,
    pub worker_id: String,
}

#[derive(Clone)]
pub struct TaskClient<Job>
where
    Job: Send + Sync + Unpin + 'static,
    Job: DeserializeOwned + Serialize,
{
    storage: Arc<Mutex<PostgresStorage<Job>>>,
}

impl<Job> TaskClient<Job>
where
    Job: Send + Sync + Unpin + 'static,
    Job: DeserializeOwned + Serialize,
{
    /// Creates a new `TaskClient` instance with a `PostgreSQL` storage backend.
    ///
    /// # Errors
    ///
    /// This function will return an error if the connection to the database fails
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let storage = init_storage(config).await?;

        Ok(Self {
            storage: Arc::new(Mutex::new(storage)),
        })
    }

    /// Push a new task to the queue
    ///
    /// # Errors
    ///
    /// This function will return an error if the job cannot be submitted
    pub async fn push<T>(&self, job: T) -> Result<()>
    where
        Job: From<T>,
    {
        self.storage.lock().await.push(job.into()).await?;

        Ok(())
    }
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
    _marker: PhantomData<fn() -> Job>,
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
    pub async fn start<F, Fut>(self, callback: F) -> Result<()>
    where
        Fut: Future<Output = Result<()>> + Send + Sync + 'static,
        F: Fn(Job, RunnerContext<Ctx>, TaskContext) -> Fut + Send + Sync + 'static,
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

async fn init_storage<Job>(config: &DatabaseConfig) -> Result<PostgresStorage<Job>> {
    let pool = PgPool::connect(&config.url).await?;
    PostgresStorage::setup(&pool).await?;

    Ok(PostgresStorage::new(pool))
}
