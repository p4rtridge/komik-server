use komik_anyway::Result;
use komik_email::mail::confirm_account::ConfirmAccount;
use komik_email::Mailing;
use komik_url::Url;

pub mod dto;

#[komik_derive::komik_service]
pub struct MailService {
    mailing: Mailing,
    url: Url,
}

impl MailService {
    /// Send a confirmation email to the specified user.
    ///
    /// # Errors
    ///
    /// This function will return an error if sending the email fails.
    #[tracing::instrument(skip_all)]
    pub async fn send_confirmation_account_mail(
        &self,
        payload: dto::ConfirmAccountMail,
    ) -> Result<()> {
        let confirmation_url = self.url.confirmation_url(&payload.confirmation_token);

        let mail = ConfirmAccount::builder()
            .username(&payload.username)
            .verify_link(&confirmation_url)
            .build();

        tracing::debug!("Sending confirmation account mail");

        self.mailing.send(payload.email.parse()?, &mail).await?;

        Ok(())
    }
}
