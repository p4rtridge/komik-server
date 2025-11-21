use crate::state::Service;
use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::{cookie, SignedCookieJar};
use komik_anyway::{Error, ErrorType};
use komik_uuid::Uuid;
use crate::consts::ACCESS_TOKEN_COOKIE_NAME;

pub struct AuthExtractor(pub Uuid);

impl FromRequestParts<Service> for AuthExtractor {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Service,
    ) -> Result<Self, Self::Rejection> {
        #[allow(irrefutable_let_patterns)]
        let Ok(cookies) = SignedCookieJar::<cookie::Key>::from_request_parts(parts, state).await else {
                komik_anyway::bail!(type = ErrorType::Unauthorized, "Missing or invalid cookies");
        };

        let Some(access_token) = cookies.get(ACCESS_TOKEN_COOKIE_NAME) else {
            komik_anyway::bail!(type = ErrorType::Unauthorized, "Missing access token cookie");
        };

        let user_id = state.auth_service.introspect(access_token.value()).await?;

        Ok(Self(user_id))
    }
}
