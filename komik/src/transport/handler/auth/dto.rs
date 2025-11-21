use serde::Deserialize;

#[derive(Deserialize)]
pub struct SignUp {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ConfirmationEmail {
    pub token: String,
}

#[derive(Deserialize)]
pub struct SignIn {
    pub username: String,
    pub password: String,
}
