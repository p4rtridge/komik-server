use axum::extract::State;
use komik_anyway::Result;
use komik_db::model::User;
use komik_json::Json;
use komik_service::auth::{dto::SignUp, AuthService};

mod dto;

#[tracing::instrument(skip_all, name = "auth_handler_sign_up")]
pub async fn sign_up(
    State(service): State<AuthService>,
    Json(payload): Json<dto::SignUp>,
) -> Result<Json<User>> {
    let payload = SignUp::builder()
        .username(payload.username)
        .email(payload.email)
        .password(payload.password)
        .build();

    Ok(Json(service.sign_up(payload).await?))
}
