use crate::consts::{
    ACCESS_TOKEN_COOKIE_NAME, CLEAR_SITE_DATA_HEADER_NAME, CLEAR_SITE_DATA_HEADER_VALUE,
    REFRESH_TOKEN_COOKIE_NAME,
};
use crate::transport::middleware::auth::AuthExtractor;
use crate::transport::responder::NoCacheResponseJson;
use crate::transport::set_cookie;
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum_extra::extract::SignedCookieJar;
use time::Duration;
use komik_anyway::Result;
use komik_extractor::Json;
use komik_service::auth::{
    dto::{SignIn, SignUp},
    AuthService,
};
use komik_util::duration_from_unix_timestamp;

mod dto;

#[tracing::instrument(skip_all, name = "auth_handler_sign_up")]
pub async fn sign_up(
    State(service): State<AuthService>,
    Json(payload): Json<dto::SignUp>,
) -> Result<NoCacheResponseJson> {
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
) -> Result<(SignedCookieJar, NoCacheResponseJson)> {
    let payload = SignIn::builder()
        .username(payload.username)
        .password(payload.password)
        .build();

    let result = service.sign_in(payload).await?;

    let cookies = set_cookie(
        cookies,
        (ACCESS_TOKEN_COOKIE_NAME, result.access_token),
        duration_from_unix_timestamp(result.access_token_expires_at),
    );
    let cookies = set_cookie(
        cookies,
        (REFRESH_TOKEN_COOKIE_NAME, result.refresh_token),
        duration_from_unix_timestamp(result.refresh_token_expires_at),
    );

    Ok((cookies, NoCacheResponseJson::new()))
}

#[tracing::instrument(skip_all, name = "auth_handler_confirm_email")]
pub async fn confirm(
    State(service): State<AuthService>,
    Query(payload): Query<dto::ConfirmationEmail>,
) -> Result<NoCacheResponseJson> {
    Ok(service.confirm_email(&payload.token).await?.into())
}

#[tracing::instrument(skip_all, name = "auth_handler_sign_out")]
pub async fn sign_out(
    cookies: SignedCookieJar,
    AuthExtractor(user_id): AuthExtractor,
) -> Result<impl IntoResponse> {
    tracing::info!(user_id = %user_id, "Signing out");
    
    let cookies = set_cookie(cookies, (ACCESS_TOKEN_COOKIE_NAME, ""), Duration::seconds(0));
    let cookies = set_cookie(cookies, (REFRESH_TOKEN_COOKIE_NAME, ""), Duration::seconds(0));

    Ok((
        [(CLEAR_SITE_DATA_HEADER_NAME, CLEAR_SITE_DATA_HEADER_VALUE)],
        cookies,
        NoCacheResponseJson::new(),
    ))
}
