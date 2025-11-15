use crate::{
    auth::dto::SignUp,
    job::{mailer::SendConfirmationMail, Job},
};
use argon2::{password_hash::SaltString, Argon2, PasswordHasher};
use garde::Validate;
use komik_anyway::{Error, Result};
use komik_db::{
    diesel, diesel_async::RunQueryDsl,
    model::{NewUser, User},
    schema::users,
    with_transaction,
    PgPool,
};
use komik_job::client::TaskClient;
use komik_util::generate_secret;
use komik_uuid::Uuid;

pub mod dto;

#[komik_derive::komik_service]
pub struct AuthService {
    db_pool: PgPool,
    task_scheduler: TaskClient<Job>,
}

impl AuthService {
    /// Registers a new user in the system.
    ///
    /// # Errors
    /// This function will return an error if:
    /// - The provided `SignUp` payload fails validation.
    /// - There is a database error during user creation.
    /// - Password hashing fails.
    /// - Pushing the email job to the task scheduler fails.
    ///
    /// # Panics
    /// This function will panic if the confirmation token is not set after user creation.
    #[tracing::instrument(skip(self), name = "auth_service_sign_up")]
    pub async fn sign_up(&self, payload: SignUp) -> Result<()> {
        payload.validate()?;

        tracing::debug!("Hashing password for new user");
        let password = payload.password;
        let hashed_password = komik_blocking::crypto(move || {
            let salt = SaltString::from_rng(&mut rand::rng());
            let argon2 = Argon2::default();

            argon2
                .hash_password(password.as_bytes(), &salt)
                .map(|hash| hash.to_string())
        })
        .await??;

        tracing::debug!("Inserting new user into the database");
        let new_user = with_transaction!(self.db_pool, |tx| {
            let confirmation_token = generate_secret();

            let user = diesel::insert_into(users::table)
                .values(NewUser {
                    id: Uuid::now_v7(),
                    username: payload.username.as_str(),
                    email: payload.email.as_str(),
                    password: hashed_password.as_str(),
                    confirmation_token: Some(confirmation_token.as_str()),
                })
                .get_result::<User>(tx)
                .await?;

            Ok::<_, Error>(user)
        })?;

        // TODO: Consider moving this into a separate task to improve responsiveness
        tracing::debug!("Scheduling confirmation email job");
        self.task_scheduler
            .push(
                SendConfirmationMail::builder()
                    .user_id(new_user.id)
                    .email(new_user.email)
                    .username(new_user.username)
                    .confirmation_token(
                        new_user
                            .confirmation_token
                            .expect("[BUG] Confirmation token should be set"),
                    )
                    .build(),
            )
            .await?;

        Ok(())
    }
}
