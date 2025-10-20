use smol_str::SmolStr;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub port: u16,
    pub log_level: Option<SmolStr>,
}
