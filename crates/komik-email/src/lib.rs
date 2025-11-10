use eyre::Result;
use komik_config::email::Config as EmailConfig;
use lettre::message::MultiPart;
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
    pub fn new(config: &EmailConfig) -> Result<Self> {
        // let transport = AsyncSmtpTransport::<Tokio1Executor>::relay(config.host.as_str())?
        //     .credentials((config.username.as_str(), config.password.as_str()).into())
        //     .build();
        // TODO: Use proper port and TLS settings from config
        let transport =
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(config.host.as_str())
                .port(1025)
                .build();

        let mailbox = Mailbox::from_str(config.sender.as_str())?;

        Ok(Self {
            sender: transport,
            sender_mailbox: mailbox,
        })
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
