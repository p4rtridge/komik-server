use eyre::{Result, WrapErr};
use jsonwebtoken::{errors::ErrorKind, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    Unknown,
    Expired,
    Invalid,
}

impl From<TokenError> for eyre::Report {
    fn from(err: TokenError) -> Self {
        match err {
            TokenError::Expired => eyre::eyre!("token has expired"),
            TokenError::Invalid => eyre::eyre!("token is invalid"),
            TokenError::Unknown => eyre::eyre!("unknown token error"),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Claims {
    pub sub: String,
    pub iss: String,
    pub exp: u64,
    pub iat: u64,
    pub nbf: u64,
}

impl Default for Claims {
    fn default() -> Self {
        let now_utc = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("[BUG] SystemTime before UNIX EPOCH!");

        Self {
            sub: String::new(),
            iss: String::new(),
            exp: 0,
            iat: now_utc.as_secs(),
            nbf: now_utc.as_secs(),
        }
    }
}

/// Encodes the given claims into a JWT using the provided secret key.
///
/// # Errors
/// This function will return an error if the encoding process fails.
pub fn encode(claims: &Claims, secret: &[u8]) -> Result<String> {
    jsonwebtoken::encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret),
    )
    .wrap_err("failed to encode JWT")
}

/// Decodes the given JWT token using the provided secret key and returns the claims.
///
/// # Errors
/// This function will return a `TokenError` if the token is expired or invalid.
///
/// # Panics
/// No panics are expected from this function.
pub fn decode(iss: &str, token: &str, secret: &[u8]) -> Result<Claims, TokenError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[iss]);

    let result =
        jsonwebtoken::decode::<Claims>(token, &DecodingKey::from_secret(secret), &validation);

    match result {
        Ok(decoded) => Ok(decoded.claims),
        Err(err) => match err.kind() {
            ErrorKind::ExpiredSignature => Err(TokenError::Expired),
            ErrorKind::InvalidToken | ErrorKind::InvalidSignature | ErrorKind::InvalidAlgorithm => Err(TokenError::Invalid),
            kind => {
                tracing::error!("JWT decoding error: {kind:?}");
                Err(TokenError::Unknown)
            }
        },
    }
}
