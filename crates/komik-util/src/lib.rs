use rand::{distr::Alphanumeric, Rng};
use sha2::{Digest, Sha512};
use time::{Duration, OffsetDateTime, UtcDateTime};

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

#[must_use]
pub fn get_token_expiry(expiration_seconds: i64) -> i64 {
    UtcDateTime::now().unix_timestamp() + expiration_seconds
}

#[must_use]
pub fn duration_from_unix_timestamp(unix_timestamp: i64) -> Duration {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let diff = now - unix_timestamp;

    Duration::seconds(diff.abs())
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
