use komik_service::mail::MailService;

#[komik_derive::komik_state(omit_axum)]
pub struct Service {
    pub mail_service: MailService
}
