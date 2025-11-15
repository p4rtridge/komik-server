use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub url: SmolStr,
    pub max_connections: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use eyre::Result;

    #[tokio::test]
    async fn load_database_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            url = "postgres://user:password@localhost/komik-db"
            max-connections = 10
        "#;
        write!(temp_file, "{config_content}")?;

        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;

        assert_eq!(config.url, "postgres://user:password@localhost/komik-db");
        assert_eq!(config.max_connections, 10);

        Ok(())
    }
}