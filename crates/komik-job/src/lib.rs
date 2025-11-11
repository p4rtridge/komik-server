use apalis_sql::{postgres::PostgresStorage, sqlx::PgPool};
use komik_anyway::Result;
use komik_config::database::Config as DatabaseConfig;

pub mod client;
pub mod worker;

async fn init_storage<Job>(config: &DatabaseConfig) -> Result<PostgresStorage<Job>> {
    let pool = PgPool::connect(&config.url).await?;
    PostgresStorage::setup(&pool).await?;

    Ok(PostgresStorage::new(pool))
}
