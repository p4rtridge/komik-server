use crate::transport::middleware::AuthExtractor;
use crate::transport::responder::ResponseJson;
use axum::extract::{Query, State};
use axum_extra::extract::SignedCookieJar;
use komik_anyway::Result;
use komik_extractor::Json;
use komik_service::auth::{
    dto::{SignIn, SignUp},
    AuthService,
};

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

#[tracing::instrument(skip_all, name = "auth_handler_sign_in")]
pub async fn sign_in(
    State(service): State<AuthService>,
    cookies: SignedCookieJar,
    Json(payload): Json<dto::SignIn>,
) -> Result<(SignedCookieJar, ResponseJson<()>)> {
    let payload = SignIn::builder()
        .username(payload.username)
        .password(payload.password)
        .build();

    let result = service.sign_in(payload).await?;

    let cookies = dto::generate_cookies(cookies, result);

    Ok((cookies, ().into()))
}

#[tracing::instrument(skip_all, name = "auth_handler_confirm_email")]
pub async fn confirm(
    State(service): State<AuthService>,
    Query(payload): Query<dto::ConfirmationEmail>,
) -> Result<ResponseJson<()>> {
    Ok(service.confirm_email(&payload.token).await?.into())
}

pub async fn test_fn(AuthExtractor(user_id): AuthExtractor) -> Result<ResponseJson<String>> {
    println!("User ID from AuthExtractor: {}", user_id);

    Ok("test".to_string().into())
}
