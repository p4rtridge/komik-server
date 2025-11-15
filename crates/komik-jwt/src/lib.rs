use eyre::{Result, WrapErr};
use jsonwebtoken::{errors::ErrorKind, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

pub enum TokenError {
    Expired,
    Invalid,
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Claims {
    pub exp: u64,
    pub sub: String,
    pub iss: String,
    pub iat: Option<u64>,
    pub nbf: Option<u64>,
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

    if let Err(err) = &result {
        return match err.kind() {
            ErrorKind::ExpiredSignature => Err(TokenError::Expired),
            _ => Err(TokenError::Invalid),
        };
    }

    Ok(result.unwrap().claims)
}

impl From<TokenError> for eyre::Report {
    fn from(err: TokenError) -> Self {
        match err {
            TokenError::Expired => eyre::eyre!("token has expired"),
            TokenError::Invalid => eyre::eyre!("token is invalid"),
        }
    }
}