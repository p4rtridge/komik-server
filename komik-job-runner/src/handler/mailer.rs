use crate::{state::Service, Runnable};
use komik_anyway::Result;
use komik_job::{RunnerContext, TaskContext};
use komik_service::job::mailer::SendConfirmationMail;
use komik_service::mail::dto::ConfirmAccountMail;

impl Runnable for SendConfirmationMail {
    type Context = RunnerContext<Service>;

    #[tracing::instrument(skip_all, name = "SendConfirmationMail::handler")]
    async fn handle(&self, ctx: Self::Context, _task_ctx: TaskContext) -> Result<()> {
        tracing::info!("Received SendConfirmationMail job for user id: {}", self.user_id);

        let mail = ConfirmAccountMail::builder()
            .user_id(self.user_id)
            .email(&self.email)
            .username(&self.username)
            .confirmation_token(&self.confirmation_token)
            .build();

        ctx.mail_service.send_confirmation_account_mail(mail).await
    }
}
