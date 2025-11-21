use diesel::{connection::set_default_instrumentation, Connection};
use diesel_async::{
    async_connection_wrapper::AsyncConnectionWrapper,
    pooled_connection::{bb8::Pool, AsyncDieselConnectionManager},
    AsyncPgConnection,
};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use komik_anyway::{Error, Result};
use komik_config::database::Config as DatabaseConfig;

pub use diesel;
pub use diesel_async;

pub type PgPool = Pool<AsyncPgConnection>;

mod instrument;
pub mod model;
pub mod pool;
pub mod schema;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

/// Connects to the `PostgresSQL` database using the provided configuration
/// and returns a connection pool.
///
/// # Arguments
///
/// * `config` - A reference to the database configuration.
///
/// # Returns
///
/// `komik_anyway::Result<PgPool>` - A result containing the connection pool or an error.
///
/// # Errors
///
/// This function will return an error if the connection to the database fails.
pub async fn connect(config: &DatabaseConfig) -> Result<PgPool> {
    let conn_str = config.url.as_str();

    komik_blocking::io({
        let conn_str = conn_str.to_string();

        move || {
            let mut migration_conn =
                AsyncConnectionWrapper::<AsyncPgConnection>::establish(&conn_str)?;

            if migration_conn
                .has_pending_migration(MIGRATIONS)
                .map_err(Error::msg)?
            {
                tracing::debug!("Applying database migrations...");

                migration_conn
                    .run_pending_migrations(MIGRATIONS)
                    .map_err(Error::msg)?;
            }

            Ok::<_, Error>(())
        }
    })
    .await??;

    let _ = set_default_instrumentation(|| Some(Box::new(instrument::TracingInstrument::new())));

    let pool_config = AsyncDieselConnectionManager::new(conn_str);

    let pool = Pool::builder()
        .max_size(config.max_connections)
        .build(pool_config)
        .await?;

    Ok(pool)
}
