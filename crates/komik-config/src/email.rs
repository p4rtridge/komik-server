use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub host: SmolStr,
    pub port: u16,
    pub username: SmolStr,
    pub password: SmolStr,
    pub allow_insecure_tls: bool,
    pub sender: SmolStr,
}

#[cfg(test)]
mod tests {
    use super::*;
    use eyre::Result;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn load_email_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            host = "smtp.example.com"
            port = 587
            username = ""
            password = ""
            allow-insecure-tls = false
            sender = ""
        "#;
        write!(temp_file, "{config_content}")?;
        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;
        assert_eq!(config.host, "smtp.example.com");
        assert_eq!(config.port, 587);
        assert_eq!(config.username, "");
        assert_eq!(config.password, "");
        assert_eq!(config.allow_insecure_tls, false);
        assert_eq!(config.sender, "");
        Ok(())
    }
}