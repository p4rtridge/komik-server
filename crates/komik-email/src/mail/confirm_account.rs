use crate::{RenderableMail, RenderedMail};
use eyre::Result;
use mrml::{mjml::Mjml, prelude::render::RenderOptions};
use sailfish::Template;
use typed_builder::TypedBuilder;

#[derive(Template, TypedBuilder)]
#[template(path = "confirm_account.mjml")]
pub struct ConfirmAccount<'a> {
    username: &'a str,
    verify_link: &'a str,
}

impl RenderableMail for ConfirmAccount<'_> {
    fn render_mail(&self) -> Result<RenderedMail> {
        let rendered_mjml = self.render()?;
        let parsed_mjml = Mjml::parse(&rendered_mjml)?.element;
        
        // TODO: Get subject from template metadata
        let subject = "Confirm your Komik account".to_string();
        
        let body = parsed_mjml.render(&RenderOptions::default())?;
        let plain_text = format!(
            "Confirm your account `{}` on Komik: {}",
            self.username, self.verify_link
        );

        Ok(RenderedMail {
            subject,
            body,
            plain_text,
        })
    }
}
