use eyre::{Result, WrapErr};
use serde::Deserialize;
use tokio::fs;

pub mod database;
pub mod email;
pub mod open_telemetry;
pub mod server;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub database: database::Config,
    pub email: email::Config,
    pub open_telemetry: Option<open_telemetry::Config>,
    pub server: server::Config,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn load_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            [server]
            name = "komik-server"
            port = 8080
            log-level = "info"

            [database]
            url = "postgres://user:password@localhost/komik-db"
            max-connections = 10

            [email]
            host = "smtp.example.com"
            username = ""
            password = ""
            sender = "komik-postie@komik.com"
        "#;

        temp_file.write_all(config_content.as_bytes())?;
        let config = Config::load(temp_file.path()).await?;
        assert_eq!(
            config.database.url,
            "postgres://user:password@localhost/komik-db"
        );
        assert_eq!(config.database.max_connections, 10);
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.name, "komik-server");
        assert_eq!(config.server.log_level.unwrap(), "info");
        assert!(config.open_telemetry.is_none());
        assert_eq!(config.email.host, "smtp.example.com");
        assert_eq!(config.email.username, "");
        assert_eq!(config.email.password, "");
        assert_eq!(config.email.sender, "komik-postie@komik.com");

        Ok(())
    }
}
