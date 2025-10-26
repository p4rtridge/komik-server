use std::fmt::Debug;
use garde::Validate;
use komik_derive::typed_builder::TypedBuilder;

#[derive(TypedBuilder, Validate)]
pub struct SignUp {
    #[garde(length(min = 6, max = 64), pattern(r"^[a-zA-Z0-9_]+$"))]
    pub username: String,
    #[garde(email)]
    pub email: String,
    #[garde(length(min = 8, max = 128))]
    pub password: String,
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