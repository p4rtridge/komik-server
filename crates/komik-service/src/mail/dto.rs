use komik_derive::typed_builder::TypedBuilder;

#[derive(TypedBuilder, Debug)]
pub struct ConfirmAccountMail {
    pub email: String,
    pub username: String,
    pub confirmation_token: String,
}
