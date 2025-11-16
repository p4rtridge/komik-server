use smol_str::SmolStr;
use komik_config::url::Config as UrlConfig;

pub struct Url {
    scheme: SmolStr,
    domain: SmolStr,
}

impl Url {
    #[must_use]
    pub fn new(config: &UrlConfig) -> Self {
        Self {
            scheme: config.scheme.clone(),
            domain: config.domain.clone(),
        }
    }

    #[must_use]
    pub fn base_url(&self) -> String {
        format!("{}://{}", self.scheme, self.domain)
    }

    #[must_use]
    pub fn confirmation_url(&self, token: &str) -> String {
        format!("{}/confirm/?token={token}", self.base_url())
    }
}
