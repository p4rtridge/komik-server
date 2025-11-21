use crate::user::dto::User;
use komik_anyway::{ErrorType, Result};
use komik_db::{
    diesel::{
        result as diesel_result, {ExpressionMethods, QueryDsl},
    },
    diesel_async::RunQueryDsl,
    model,
    schema::users,
    with_connection,
    PgPool,
};

pub mod dto;

#[komik_derive::komik_service]
pub struct UserService {
    db_pool: PgPool,
}

impl UserService {
    /// Retrieves the profile of a user by their ID.
    ///
    /// # Errors
    /// This function will return an error if:
    /// - There is a database error during the retrieval.
    /// - The user with the specified ID does not exist.
    #[tracing::instrument(skip(self), name = "user_service_profile")]
    pub async fn profile(&self, user_id: komik_uuid::Uuid) -> Result<User> {
        let user = with_connection!(self.db_pool, |tx| {
            let result = users::table
                .filter(users::id.eq(user_id))
                .first::<model::User>(tx)
                .await;

            if matches!(&result, Err(diesel_result::Error::NotFound)) {
                komik_anyway::bail!(type = ErrorType::NotFound, "User not found");
            }

            result.map_err(Into::into)
        })?;

        Ok(User {
            id: user.id,
            username: user.username,
            created_at: user.created_at,
        })
    }
}
