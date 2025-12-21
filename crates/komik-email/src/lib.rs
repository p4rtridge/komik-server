use eyre::Result;
use komik_config::email::Config as EmailConfig;
use lettre::message::MultiPart;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{message::Mailbox, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::str::FromStr;

pub mod mail;

pub struct RenderedMail {
    pub subject: String,
    pub body: String,
    pub plain_text: String,
}

pub trait RenderableMail {
    /// Render the email content.
    ///
    /// # Errors
    ///
    /// This function will return an error if rendering fails.
    fn render_mail(&self) -> Result<RenderedMail>;
}

pub struct Mailing {
    sender: AsyncSmtpTransport<Tokio1Executor>,
    sender_mailbox: Mailbox,
}

impl Mailing {
    /// Create a new Mailing instance from the given email configuration.
    ///
    /// # Errors
    ///
    /// This function will return an error if the SMTP transport or mailbox creation fails.
    ///
    /// # Panics
    ///
    /// This function will panic if TLS parameters cannot be created.
    pub fn new(config: &EmailConfig) -> Self {
        let email_host = config.host.to_string();

        let transport = AsyncSmtpTransport
            ::<Tokio1Executor>::builder_dangerous(email_host.as_str())
            .port(config.port)
            .credentials(Credentials::new(
                config.username.to_string(),
                config.password.to_string())
            )
            .tls(Tls::Required(TlsParameters::builder(email_host)
                .dangerous_accept_invalid_hostnames(config.allow_insecure_tls)
                .dangerous_accept_invalid_certs(config.allow_insecure_tls)
                .build()
                .expect("[BUG] Failed to create TLS parameters for email transport")))
            .build();

        let mailbox = Mailbox::from_str(config.sender.as_str())
            .expect("[BUG] Failed to create sender mailbox from email config");

        Self {
            sender: transport,
            sender_mailbox: mailbox,
        }
    }

    /// Email the specified address using the provided mail content.
    ///
    /// # Errors
    ///
    /// This function will return an error if sending the email fails.
    pub async fn send<M>(&self, address: Mailbox, mail: &M) -> Result<()>
    where
        M: RenderableMail + Send + Sync,
    {
        tracing::debug!("Rendering email");
        let rendered = mail.render_mail()?;

        tracing::debug!("Building email message");
        let message = Message::builder()
            .from(self.sender_mailbox.clone())
            .to(address)
            .subject(rendered.subject)
            .multipart(MultiPart::alternative_plain_html(
                rendered.plain_text,
                rendered.body,
            ))?;

        tracing::debug!("Sending email");
        self.sender.send(message).await?;
        Ok(())
    }
}
