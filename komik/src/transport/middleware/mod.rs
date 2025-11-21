use crate::state::Service;
use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::{cookie, SignedCookieJar};
use komik_anyway::{Error, ErrorType};
use komik_uuid::Uuid;
use std::str::FromStr;

pub struct AuthExtractor(pub Uuid);

impl FromRequestParts<Service> for AuthExtractor {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Service,
    ) -> Result<Self, Self::Rejection> {
        let cookies = SignedCookieJar::<cookie::Key>::from_request_parts(parts, state).await;

        #[allow(irrefutable_let_patterns)]
        let Ok(cookies) = cookies else {
            komik_anyway::bail!(type = ErrorType::Unauthorized, "Missing or invalid cookies");
        };

        let Some(access_token) = cookies.get("access_token") else {
            komik_anyway::bail!(type = ErrorType::Unauthorized, "Missing access token cookie");
        };

        let decoded_id = state.auth_service.introspect(access_token.value()).await?;
        let user_id = Uuid::from_str(&decoded_id)?;
        
        Ok(Self(user_id))
    }
}
