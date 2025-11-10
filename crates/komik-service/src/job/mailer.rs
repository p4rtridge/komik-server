use komik_derive::typed_builder::TypedBuilder;
use komik_uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(TypedBuilder, Debug, Deserialize, Serialize)]
pub struct SendConfirmationMail {
    pub user_id: Uuid,
    pub email: String,
    pub username: String,
    pub confirmation_token: String,
}
