use eyre::{Result, WrapErr};
use serde::Deserialize;
use tokio::fs;

pub mod auth;
pub mod database;
pub mod email;
pub mod open_telemetry;
pub mod server;
pub mod url;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub auth: auth::Config,
    pub database: database::Config,
    pub email: email::Config,
    pub open_telemetry: Option<open_telemetry::Config>,
    pub server: server::Config,
    pub url: url::Config,
}

impl Config {
    /// Load configuration from a TOML file.
    ///
    /// # Arguments
    ///
    /// `path` - A path to the TOML configuration file.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or parsed.
    ///
    /// # Returns
    /// `Result<Config>` - The loaded configuration or an error if loading fails.
    pub async fn load<P>(path: P) -> Result<Self>
    where
        P: AsRef<std::path::Path>,
    {
        let content = fs::read_to_string(path).await?;
        toml::from_str(&content).wrap_err("Failed to parse config file")
    }
}
