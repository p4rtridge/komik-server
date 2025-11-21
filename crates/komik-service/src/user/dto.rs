use komik_uuid::Uuid;
use serde::Serialize;
use time::PrimitiveDateTime;

#[derive(Serialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub created_at: PrimitiveDateTime,
}
