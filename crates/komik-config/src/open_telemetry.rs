use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub exporter_endpoint: SmolStr,
    pub tracing_sample_rate: f64,
}
