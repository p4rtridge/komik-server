use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub url: SmolStr,
    pub tracing_sample_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use eyre::Result;

    #[tokio::test]
    async fn load_open_telemetry_config() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        let config_content = r#"
            url = "http://localhost:4317"
            tracing-sample-rate = 0.5
        "#;
        write!(temp_file, "{config_content}")?;

        let content = tokio::fs::read_to_string(temp_file.path()).await?;
        let config: Config = toml::from_str(&content)?;

        assert_eq!(config.url, "http://localhost:4317");
        assert_eq!(config.tracing_sample_rate, 0.5f64);

        Ok(())
    }
}