use crate::job::mailer::confirmation::SendConfirmationMail;
use derive_more::From;
use serde::{Deserialize, Serialize};

pub mod mailer;

#[derive(Debug, From, Deserialize, Serialize)]
pub enum Job {
    SendConfirmationMail(SendConfirmationMail),
}
