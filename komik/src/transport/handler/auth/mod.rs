use crate::transport::responder::ResponseJson;
use axum::extract::{Query, State};
use komik_anyway::Result;
use komik_extractor::Json;
use komik_service::auth::{dto::{AuthToken, SignUp, SignIn}, AuthService};

mod dto;

#[tracing::instrument(skip_all, name = "auth_handler_sign_up")]
pub async fn sign_up(
    State(service): State<AuthService>,
    Json(payload): Json<dto::SignUp>,
) -> Result<ResponseJson<()>> {
    let payload = SignUp::builder()
        .username(payload.username)
        .email(payload.email)
        .password(payload.password)
        .build();

    Ok(service.sign_up(payload).await?.into())
}

#[tracing::instrument(skip_all, name = "auth_handler_confirm_email")]
pub async fn confirm(
    State(service): State<AuthService>,
    Query(payload): Query<dto::ConfirmationEmail>
) -> Result<ResponseJson<()>> {
    Ok(service.confirm_email(&payload.token).await?.into())
}

#[tracing::instrument(skip_all, name = "auth_handler_sign_in")]
pub async fn sign_in(
    State(service): State<AuthService>,
    Json(payload): Json<dto::SignIn>,
) -> Result<ResponseJson<AuthToken>> {
    let payload = SignIn::builder()
        .username(payload.username)
        .password(payload.password)
        .build();
    
    Ok(service.sign_in(payload).await?.into())
}