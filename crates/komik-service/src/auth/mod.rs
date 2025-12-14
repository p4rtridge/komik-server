use crate::{
    auth::dto::{AuthToken, SignIn, SignUp},
    job::{Job, mailer::SendConfirmationMail},
};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use garde::Validate;
use komik_anyway::{ErrorType, Result};
use komik_db::{
    PgPool,
    diesel::{self, ExpressionMethods, OptionalExtension, QueryDsl, result as diesel_result},
    diesel_async::RunQueryDsl,
    model::{NewUser, User},
    schema::users,
    with_connection, with_transaction,
};
use komik_job::client::TaskClient;
use komik_jwt::{Claims, TokenError};
use komik_util::{get_token_expiry, hash_secret};
use komik_uuid::Uuid;
use std::str::FromStr;

pub mod dto;

#[komik_derive::komik_service]
pub struct AuthService {
    db_pool: PgPool,
    task_scheduler: TaskClient<Job>,
    #[builder(setter(transform = |s: &str| hash_secret(s)))]
    secret_key: [u8; 64],
    issuer: String,
    confirmation_token_expiration_seconds: i64,
    access_token_expiration_seconds: i64,
    refresh_token_expiration_seconds: i64,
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

        let hashed_password = komik_blocking::crypto(move || {
            let salt = SaltString::generate(&mut OsRng);
            let argon2 = Argon2::default();

            argon2
                .hash_password(payload.password.as_bytes(), &salt)
                .map(|hash| hash.to_string())
        })
        .await??;

        tracing::debug!("Inserting new user into the database");
        let new_user = with_transaction!(self.db_pool, |tx| {
            let result = diesel::insert_into(users::table)
                .values(NewUser {
                    id: Uuid::now_v7(),
                    username: payload.username.as_str(),
                    email: payload.email.as_str(),
                    password: hashed_password.as_str(),
                })
                .get_result::<User>(tx)
                .await;

            if let Err(diesel_result::Error::DatabaseError(
                diesel_result::DatabaseErrorKind::UniqueViolation,
                _,
            )) = &result
            {
                komik_anyway::bail!(type = ErrorType::Conflict, "Username or email already exists")
            }

            result.map_err(Into::into)
        })?;

        tracing::debug!("Scheduling confirmation email job");

        let claims = Claims {
            exp: get_token_expiry(self.confirmation_token_expiration_seconds),
            sub: new_user.id.to_string(),
            iss: self.issuer.clone(),
            ..Default::default()
        };
        let confirmation_token = komik_jwt::encode(&claims, &self.secret_key)?;

        let job = SendConfirmationMail::builder()
            .user_id(new_user.id)
            .email(new_user.email)
            .username(new_user.username)
            .confirmation_token(confirmation_token)
            .build();

        self.task_scheduler.push(job).await?;

        Ok(())
    }

    /// Authenticates a user and returns an authentication token upon successful sign-in.
    ///
    /// # Errors
    /// This function will return an error if:
    /// - The username does not exist.
    /// - The email is not confirmed.
    /// - The password is incorrect.
    #[tracing::instrument(skip(self), name = "auth_service_sign_in")]
    pub async fn sign_in(&self, payload: SignIn) -> Result<AuthToken> {
        tracing::debug!("Fetching user from the database");
        let user = with_connection!(self.db_pool, |tx| {
            users::table
                .filter(users::username.eq(payload.username))
                .first::<User>(tx)
                .await
                .optional()
        })?;

        tracing::debug!("Verifying user credentials");
        let Some(user) = user else {
            komik_anyway::bail!(type = ErrorType::Forbidden, "Wrong username or password");
        };

        if !user.is_email_confirmed {
            komik_anyway::bail!(type = ErrorType::Unauthorized, "Email not confirmed");
        }

        let is_valid = komik_blocking::crypto(move || {
            let password_hash = PasswordHash::new(user.password.as_str())?;
            let argon2 = Argon2::default();

            let result = argon2
                .verify_password(payload.password.as_bytes(), &password_hash)
                .is_ok();

            Ok::<_, komik_anyway::Error>(result)
        })
        .await??;

        if !is_valid {
            komik_anyway::bail!(type = ErrorType::Forbidden, "Wrong username or password");
        }

        tracing::debug!("Generating authentication tokens");
        let claims = Claims {
            sub: user.id.to_string(),
            iss: self.issuer.clone(),
            ..Default::default()
        };

        let access_claims = Claims {
            exp: get_token_expiry(self.access_token_expiration_seconds),
            ..claims.clone()
        };
        let access_token = komik_jwt::encode(&access_claims, &self.secret_key)?;

        let refresh_claims = Claims {
            exp: get_token_expiry(self.refresh_token_expiration_seconds),
            ..claims
        };
        let refresh_token = komik_jwt::encode(&refresh_claims, &self.secret_key)?;

        Ok(AuthToken {
            access_token,
            access_token_expires_at: access_claims.exp,
            refresh_token,
            refresh_token_expires_at: refresh_claims.exp,
        })
    }

    /// Marks a user's email as confirmed based on the provided confirmation token.
    ///
    /// # Errors
    /// This function will return an error if:
    /// - The confirmation token is expired.
    /// - The confirmation token is invalid.
    /// - The user ID cannot be parsed from the token.
    #[tracing::instrument(skip_all, name = "auth_service_confirm_email")]
    pub async fn confirm_email(&self, token: &str) -> Result<()> {
        let user_id = self.introspect_token(token)?;

        tracing::debug!("Updating user email confirmation status in the database");
        let affected = with_connection!(self.db_pool, |tx| {
            let affected = diesel::update(users::table)
                .filter(users::id.eq(user_id))
                .filter(users::is_email_confirmed.eq(false))
                .set(users::is_email_confirmed.eq(true))
                .execute(tx)
                .await?;

            Ok::<_, komik_anyway::Error>(affected)
        })?;
        if affected == 0 {
            komik_anyway::bail!(
                type = ErrorType::NotFound,
                "No unconfirmed user found for the provided token"
            );
        }

        Ok(())
    }

    /// Introspects a given token and returns its claims.
    ///
    /// # Errors
    /// This function will return an error if:
    /// - The token is expired.
    /// - The token is invalid.
    #[tracing::instrument(skip_all, name = "auth_service_introspect")]
    pub async fn introspect(&self, token: &str) -> Result<Uuid> {
        self.introspect_token(token)
    }

    fn introspect_token(&self, token: &str) -> Result<Uuid> {
        tracing::debug!("Decoding token");

        let decoded = match komik_jwt::decode(&self.issuer, token, &self.secret_key) {
            Ok(decoded) => decoded,
            Err(TokenError::Invalid) => {
                komik_anyway::bail!(type = ErrorType::Unauthorized, "Invalid token");
            }
            Err(TokenError::Expired) => {
                komik_anyway::bail!(type = ErrorType::Unauthorized, "Token has expired");
            }
            Err(TokenError::Unknown) => {
                komik_anyway::bail!("Token decoding error");
            }
        };

        let user_id = Uuid::from_str(&decoded.sub)?;

        Ok(user_id)
    }
}
