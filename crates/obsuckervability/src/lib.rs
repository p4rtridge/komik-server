use confik::server::Config as ServerConfig;
use eyre::{Result, WrapErr};
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt, Layer, Registry};

/// Initialize observability components such as tracing.
///
/// # Arguments
/// * `config` - A reference to the server configuration.
///
/// # Errors
///
/// Returns an error if the initialization fails.
/// # Returns
///
/// `Result<()>` - Ok if initialization is successful, otherwise an error.
pub fn init(config: &ServerConfig) -> Result<()> {
    init_tracer(config)?;

    Ok(())
}

fn init_tracer(config: &ServerConfig) -> Result<()> {
    let env_filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse(config.log_level.as_deref().unwrap_or("info"))
        .wrap_err("Failed to parse EnvFilter from config")?;

    let subscriber =
        Registry::default().with(tracing_subscriber::fmt::layer().with_filter(env_filter));

    tracing::subscriber::set_global_default(subscriber)
        .wrap_err("Failed to set global tracing subscriber")?;

    Ok(())
}
