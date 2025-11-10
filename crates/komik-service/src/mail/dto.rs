use komik_derive::typed_builder::TypedBuilder;
use komik_uuid::Uuid;

#[derive(TypedBuilder, Debug)]
pub struct ConfirmAccountMail<'a> {
    pub user_id: Uuid,
    pub email: &'a str,
    pub username: &'a str,
    pub confirmation_token: &'a str,
}
