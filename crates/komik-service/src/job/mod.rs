use derive_more::From;
use serde::{Deserialize, Serialize};

pub mod mailer;

#[derive(Clone, Debug, From, Deserialize, Serialize)]
pub enum Job {
    SendConfirmationMail(mailer::SendConfirmationMail),
}
