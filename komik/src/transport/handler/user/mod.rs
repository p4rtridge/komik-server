use crate::transport::middleware::auth::AuthExtractor;
use crate::transport::responder::PrivateCacheResponseJson;
use axum::extract::State;
use komik_anyway::Result;
use komik_service::user::{dto, UserService};

#[tracing::instrument(skip_all, name = "user_handler_profile")]
pub async fn profile(
    State(service): State<UserService>,
    AuthExtractor(user_id): AuthExtractor,
) -> Result<PrivateCacheResponseJson<dto::User>> {
    let result = service.profile(user_id).await?;

    Ok(result.into())
}
