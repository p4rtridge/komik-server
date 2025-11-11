use crate::init_storage;
use apalis::prelude::Storage;
use apalis_sql::postgres::PostgresStorage;
use komik_config::database::Config as DatabaseConfig;
use serde::{de::DeserializeOwned, Serialize};
use tokio::sync::Mutex;
use triomphe::Arc;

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
    pub async fn new(config: &DatabaseConfig) -> komik_anyway::Result<Self> {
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
    pub async fn push<T>(&self, job: T) -> komik_anyway::Result<()>
    where
        Job: From<T>,
    {
        self.storage.lock().await.push(job.into()).await?;

        Ok(())
    }
}
