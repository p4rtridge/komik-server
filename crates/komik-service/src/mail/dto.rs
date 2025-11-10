use komik_derive::typed_builder::TypedBuilder;

#[derive(TypedBuilder, Debug)]
pub struct ConfirmAccountMail<'a> {
    pub email: &'a str,
    pub username: &'a str,
    pub confirmation_token: &'a str,
}
