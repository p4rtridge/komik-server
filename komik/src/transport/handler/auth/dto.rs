use axum_extra::extract::{
    cookie::{Cookie, SameSite},
    SignedCookieJar,
};
use komik_service::auth::dto::AuthToken;
use serde::Deserialize;
use time::OffsetDateTime;

#[derive(Deserialize)]
pub struct SignUp {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ConfirmationEmail {
    pub token: String,
}

#[derive(Deserialize)]
pub struct SignIn {
    pub username: String,
    pub password: String,
}

pub fn generate_cookies(cookies: SignedCookieJar, result: AuthToken) -> SignedCookieJar {
    let access_cookie = Cookie::build(("access_token", result.access_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .domain("localhost")
        .expires(
            #[allow(clippy::cast_possible_wrap)]
            OffsetDateTime::from_unix_timestamp(result.access_token_expires_at as i64)
                .expect("[BUG] failed to convert unix timestamp to datetime"),
        )
        .build();

    let refresh_cookie = Cookie::build(("refresh_token", result.refresh_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .domain("localhost")
        .expires(
            #[allow(clippy::cast_possible_wrap)]
            OffsetDateTime::from_unix_timestamp(result.refresh_token_expires_at as i64)
                .expect("[BUG] failed to convert unix timestamp to datetime"),
        )
        .build();

    cookies.add(access_cookie).add(refresh_cookie)
}
