use crate::{job::Job, Context as JobContext, RunnerContext, WorkerContext};
use apalis::prelude::{Storage, TaskId, WorkerBuilder, WorkerFactoryFn};
use apalis_sql::{postgres::PostgresStorage, sqlx::PgPool};
use eyre::Result;
use komik_config::database::Config as DatabaseConfig;
use tokio::sync::Mutex;
use triomphe::Arc;

#[derive(Clone)]
pub struct TaskClient {
    storage: Arc<Mutex<PostgresStorage<Job>>>,
}

impl TaskClient {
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

pub struct TaskWorker {
    name: String,
    ctx: JobContext,
    storage: PostgresStorage<Job>,
}

impl TaskWorker {
    /// Creates a new `TaskWorker` instance with a `PostgreSQL` storage backend.
    ///
    /// # Errors
    ///
    /// This function will return an error if the connection to the database fails
    pub async fn new(config: &DatabaseConfig, name: String, ctx: JobContext) -> Result<Self> {
        let storage = init_storage(config).await?;

        Ok(Self { name, ctx, storage })
    }

    /// Starts the worker to process tasks from the queue
    ///
    /// # Errors
    ///
    /// This function will return an error if the worker fails to start
    pub async fn start<F, Fut>(self, f: F) -> Result<()>
    where
        F: Fn(Job, RunnerContext, WorkerContext, TaskId) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<()>> + Send + Sync + 'static,
    {
        WorkerBuilder::new(self.name)
            .data(self.ctx)
            .backend(self.storage)
            .build_fn(f)
            .run()
            .await;

        Ok(())
    }
}

async fn init_storage(config: &DatabaseConfig) -> Result<PostgresStorage<Job>> {
    let pool = PgPool::connect(&config.url).await?;
    PostgresStorage::setup(&pool).await?;

    Ok(PostgresStorage::new(pool))
}
