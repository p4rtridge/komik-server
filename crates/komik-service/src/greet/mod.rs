use komik_anyway::Result;
use komik_db::{
    diesel::{QueryDsl, SelectableHelper},
    diesel_async::RunQueryDsl,
    model::User,
    schema::users,
    with_connection,
    PgPool,
};

#[komik_derive::komik_service]
pub struct GreetService {
    db_pool: PgPool,
}

impl GreetService {
    #[allow(clippy::missing_errors_doc)]
    #[tracing::instrument(skip(self))]
    pub async fn get_greeter(&self) -> Result<()> {
        tracing::info!("Greeter called");

        with_connection!(self.db_pool, |tx| {
            users::table.select(User::as_select()).load(tx)
        })?;

        Ok(())
    }
}
