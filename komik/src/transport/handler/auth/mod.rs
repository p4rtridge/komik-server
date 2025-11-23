use crate::consts::{ACCESS_TOKEN_COOKIE_NAME, REFRESH_TOKEN_COOKIE_NAME};
use crate::transport::middleware::auth::AuthExtractor;
use crate::transport::responder::ResponseJson;
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::SignedCookieJar;
use komik_anyway::Result;
use komik_extractor::Json;
use komik_service::auth::dto::AuthToken;
use komik_service::auth::{
    dto::{SignIn, SignUp},
    AuthService,
};
use time::OffsetDateTime;

mod dto;

#[tracing::instrument(skip_all, name = "auth_handler_sign_up")]
pub async fn sign_up(
    State(service): State<AuthService>,
    Json(payload): Json<dto::SignUp>,
) -> Result<ResponseJson> {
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
) -> Result<(SignedCookieJar, ResponseJson)> {
    let payload = SignIn::builder()
        .username(payload.username)
        .password(payload.password)
        .build();

    let result = service.sign_in(payload).await?;

    let cookies = set_auth_cookies(cookies, result);

    Ok((cookies, ResponseJson::new()))
}

#[tracing::instrument(skip_all, name = "auth_handler_confirm_email")]
pub async fn confirm(
    State(service): State<AuthService>,
    Query(payload): Query<dto::ConfirmationEmail>,
) -> Result<ResponseJson> {
    Ok(service.confirm_email(&payload.token).await?.into())
}

#[tracing::instrument(skip_all, name = "auth_handler_sign_out")]
pub async fn sign_out(AuthExtractor(user_id): AuthExtractor) -> Result<impl IntoResponse> {
    tracing::info!(user_id = %user_id, "Signing out");

    Ok(([("Clear-Site-Data", "\"cache\", \"cookies\"")], ResponseJson::new()))
}

fn set_auth_cookies(cookies: SignedCookieJar, result: AuthToken) -> SignedCookieJar {
    let access_cookie = Cookie::build((ACCESS_TOKEN_COOKIE_NAME, result.access_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        // TODO: make domain configurable
        .domain("localhost")
        .path("/")
        .expires(
            #[allow(clippy::cast_possible_wrap)]
            OffsetDateTime::from_unix_timestamp(result.access_token_expires_at as i64)
                .expect("[BUG] Access token unix timestamp is invalid"),
        )
        .build();

    let refresh_cookie = Cookie::build((REFRESH_TOKEN_COOKIE_NAME, result.refresh_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        // TODO: make domain configurable
        .domain("localhost")
        .path("/")
        .expires(
            #[allow(clippy::cast_possible_wrap)]
            OffsetDateTime::from_unix_timestamp(result.refresh_token_expires_at as i64)
                .expect("[BUG] Refresh token unix timestamp is invalid"),
        )
        .build();

    cookies.add(access_cookie).add(refresh_cookie)
}
