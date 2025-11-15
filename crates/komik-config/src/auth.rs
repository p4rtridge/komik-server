use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub issuer: SmolStr,
    pub secret: SmolStr,
    pub confirmation_token_expiration_seconds: u64,
    pub access_token_expiration_seconds: u64,
    pub refresh_token_expiration_seconds: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use eyre::Result;
    
    #[tokio::test]
    async fn load_auth_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            issuer = "komik-app"
            secret = "supersecretkey"
            confirmation-token-expiration-seconds = 3600
            access-token-expires-after-seconds = 1800
            refresh-token-expires-after-seconds = 7200
        "#;
        write!(temp_file, "{config_content}")?;
        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;
        assert_eq!(config.issuer, "komik-app");
        assert_eq!(config.secret, "supersecretkey");
        assert_eq!(config.confirmation_token_expiration_seconds, 3600);
        assert_eq!(config.access_token_expiration_seconds, 1800);
        assert_eq!(config.refresh_token_expiration_seconds, 7200);
        Ok(())
    }
}