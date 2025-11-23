use garde::Validate;
use komik_derive::typed_builder::TypedBuilder;
use serde::Serialize;
use std::fmt::Debug;
use std::fmt::Write;
use zxcvbn::zxcvbn;

const MIN_PASSWORD_STRENGTH_SCORE: zxcvbn::Score = zxcvbn::Score::Three;

#[derive(TypedBuilder, Validate)]
pub struct SignUp {
    #[garde(length(min = 6, max = 64), pattern(r"^[a-zA-Z0-9_]+$"))]
    pub username: String,
    #[garde(email)]
    pub email: String,
    #[garde(custom(is_strong_password))]
    pub password: String,
}

fn is_strong_password<T>(password: &str, _context: &T) -> garde::Result {
    let entropy = zxcvbn(password, &[]);

    if entropy.score() < MIN_PASSWORD_STRENGTH_SCORE {
        let feedback = entropy.feedback().map_or_else(
            || "Password is too weak".into(),
            |fb| {
                let mut feedback = String::from("\n");

                for suggestion in fb.suggestions() {
                    let _ = writeln!(feedback, "{suggestion}");
                }

                if let Some(warning) = fb.warning() {
                    let _ = writeln!(feedback, "Warning:\n{warning}");
                }

                feedback
            },
        );

        return Err(garde::Error::new(feedback));
    }

    Ok(())
}

impl Debug for SignUp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignUp")
            .field("username", &self.username)
            .field("email", &self.email)
            .field("password", &"********")
            .finish()
    }
}

#[derive(TypedBuilder)]
pub struct SignIn {
    pub username: String,
    pub password: String,
}

impl Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignIn")
            .field("username", &self.username)
            .field("password", &"********")
            .finish()
    }
}

#[derive(Serialize)]
pub struct AuthToken {
    pub access_token: String,
    pub access_token_expires_at: i64,
    pub refresh_token: String,
    pub refresh_token_expires_at: i64,
}
