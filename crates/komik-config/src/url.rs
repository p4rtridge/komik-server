use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub scheme: SmolStr,
    pub domain: SmolStr,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use eyre::Result;
    
    #[tokio::test]
    async fn load_url_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            scheme = "https"
            domain = "komik.com"
        "#;
        write!(temp_file, "{config_content}")?;
        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;
        assert_eq!(config.scheme, "https");
        assert_eq!(config.domain, "komik.com");
        Ok(())
    }
}