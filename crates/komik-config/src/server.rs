use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub name: SmolStr,
    pub port: u16,
    pub log_level: Option<SmolStr>,
    pub secret_key: SmolStr,
}

#[cfg(test)]
mod tests {
    use super::*;
    use eyre::Result;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn load_server_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            name = "komik-server"
            port = 8080
            log-level = "info"
            secret-key = "super-secret-key"
        "#;
        write!(temp_file, "{config_content}")?;

        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;

        assert_eq!(config.name, "komik-server");
        assert_eq!(config.port, 8080);
        assert_eq!(config.log_level.as_deref(), Some("info"));
        assert_eq!(config.secret_key, "super-secret-key");

        Ok(())
    }
}
