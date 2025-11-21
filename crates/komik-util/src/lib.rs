use rand::{distr::Alphanumeric, Rng};
use sha2::{Digest, Sha512};
use time::UtcDateTime;

#[must_use]
#[inline]
pub fn generate_secret() -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .map(char::from)
        .take(32)
        .collect()
}

/// Hashes the provided secret string using SHA-256 and returns a 32-byte array.
///
/// # Panics
/// This function will panic if the provided secret is less than 32 bytes long.
#[must_use]
pub fn hash_secret(secret: &str) -> [u8; 64] {
    assert!(
        secret.len() >= 64,
        "JWT secret must be at least 64 bytes long"
    );

    Sha512::digest(secret.as_bytes()).into()
}

#[allow(clippy::cast_sign_loss)]
#[must_use]
pub fn get_token_expiry(expiration_seconds: u64) -> u64 {
    UtcDateTime::now().unix_timestamp() as u64 + expiration_seconds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_secret() {
        let secret = generate_secret();

        assert_eq!(secret.len(), 32);

        assert!(
            secret
                .chars()
                .all(|c| c.is_ascii_alphanumeric() && c.is_ascii())
        );

        let secret2 = generate_secret();
        assert_ne!(secret, secret2);
    }

    #[test]
    fn test_hash_secret() {
        let secret = "this_is_a_test_secret_string_12345_67890!@#$%^&*()_+jqeadwdjiwajdiaowjdiowajdiowajdiowajdiowajd";
        let hash = hash_secret(secret);
        assert_eq!(hash.len(), 64);
    }
}
