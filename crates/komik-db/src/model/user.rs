use crate::schema;
use diesel::{Identifiable, Queryable, Selectable};
use komik_uuid::Uuid;
use time::PrimitiveDateTime;

#[derive(Identifiable, Queryable, Selectable)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[diesel(table_name = schema::users)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub password: Option<String>,
    pub is_email_confirmed: bool,
    pub confirmation_token: Option<String>,
    pub confirmation_expires_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
