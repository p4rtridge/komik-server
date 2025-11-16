use crate::state::{Service, ServiceInner};
use komik_anyway::Result;
use komik_config::Config;
use komik_email::Mailing;
use komik_service::mail::MailService;
use komik_url::Url;
use komik_uuid::Uuid;

pub mod handler;
pub mod state;

#[must_use]
pub fn worker_name() -> String {
    Uuid::new_v4().to_string()
}

/// Initializes the worker context for the job runner.
///
/// # Errors
///
/// This function returns an error if the context initialization fails.
pub fn init_service(config: &Config) -> Result<Service> {
    let mailing = Mailing::new(&config.email)?;
    let url = Url::new(&config.url);

    let mail_service = MailService::builder().mailing(mailing).url(url).build();

    Ok(ServiceInner { mail_service }.into())
}
