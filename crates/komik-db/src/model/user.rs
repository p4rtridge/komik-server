use crate::schema;
use diesel::{Identifiable, Insertable, Queryable, Selectable};
use komik_uuid::Uuid;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;

#[derive(Identifiable, Queryable, Selectable, Serialize, Deserialize)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[diesel(table_name = schema::users)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub is_email_confirmed: bool,
    pub confirmation_token: Option<String>,
    pub confirmation_expires_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = schema::users)]
pub struct NewUser<'a> {
    pub id: Uuid,
    pub username: &'a str,
    pub email: &'a str,
    pub password: &'a str,
    pub confirmation_token: Option<&'a str>,
}
