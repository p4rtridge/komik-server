use anyway::{Error, Result};
use confik::database::Config as DatabaseConfig;
use diesel::Connection;
use diesel_async::{
    async_connection_wrapper::AsyncConnectionWrapper,
    pooled_connection::{bb8::Pool, AsyncDieselConnectionManager},
    AsyncPgConnection,
};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub type PgPool = Pool<AsyncPgConnection>;

pub mod schema;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

/// Connects to the `PostgreSQL` database using the provided configuration
/// and returns a connection pool.
///
/// # Arguments
///
/// * `config` - A reference to the database configuration.
///
/// # Returns
///
/// `anyway::Result<PgPool>` - A result containing the connection pool or an error.
///
/// # Errors
///
/// This function will return an error if the connection to the database fails.
pub async fn connect(config: &DatabaseConfig) -> Result<PgPool> {
    blowcking::io({
        let conn_str = config.url.clone();

        move || {
            let mut migration_conn =
                AsyncConnectionWrapper::<AsyncPgConnection>::establish(conn_str.as_str())?;

            if migration_conn
                .has_pending_migration(MIGRATIONS)
                .map_err(Error::msg)?
            {
                tracing::info!("Applying database migrations...");

                migration_conn
                    .run_pending_migrations(MIGRATIONS)
                    .map_err(Error::msg)?;
            }

            Ok::<_, Error>(())
        }
    })
    .await??;

    let pool_config = AsyncDieselConnectionManager::new(config.url.as_str());

    let pool = Pool::builder()
        .max_size(config.max_connections)
        .build(pool_config)
        .await?;

    Ok(pool)
}
