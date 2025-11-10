use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub host: SmolStr,
    pub username: SmolStr,
    pub password: SmolStr,
    pub sender: SmolStr,
}
