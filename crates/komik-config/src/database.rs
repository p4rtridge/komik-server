#![allow(clippy::struct_field_names)]

use serde::Deserialize;
use smol_str::SmolStr;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub url: SmolStr,
    pub max_connections: u32,
}
