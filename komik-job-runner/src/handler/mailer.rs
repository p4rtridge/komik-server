use crate::{handler::Runnable, state::Service};
use komik_anyway::Result;
use komik_job::worker::{RunnerContext, TaskContext};
use komik_service::job::mailer::SendConfirmationMail;
use komik_service::mail::dto::ConfirmAccountMail;

impl Runnable for SendConfirmationMail {
    type Context = RunnerContext<Service>;

    #[tracing::instrument(
        skip_all,
        fields(user_id = %self.user_id),
        name = "SendConfirmationMail::handler"
    )]
    async fn handle(self, ctx: Self::Context, _task_ctx: TaskContext) -> Result<()> {
        tracing::info!("Received SendConfirmationMail");

        let mail = ConfirmAccountMail::builder()
            .email(self.email)
            .username(self.username)
            .confirmation_token(self.confirmation_token)
            .build();

        ctx.mail_service.send_confirmation_account_mail(mail).await
    }
}
