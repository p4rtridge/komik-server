use komik_anyway::Result;
use komik_email::mail::confirm_account::ConfirmAccount;
use komik_email::Mailing;

pub mod dto;

#[komik_derive::komik_service]
pub struct MailService {
    mailing: Mailing,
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
        payload: dto::ConfirmAccountMail<'_>,
    ) -> Result<()> {
        let mail = ConfirmAccount::builder()
            .username(payload.username)
            // TODO: Generate actual link
            .verify_link("https://komik.com/verify?token=dummy")
            .build();

        tracing::debug!("Sending confirmation account mail");

        self.mailing.send(payload.email.parse()?, &mail).await?;

        Ok(())
    }
}
