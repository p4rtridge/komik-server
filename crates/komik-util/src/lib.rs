use rand::distr::Alphanumeric;
use rand::Rng;

#[must_use]
#[inline]
pub fn generate_secret() -> String {
    // Alphanumeric samples are always valid ASCII characters, so from_utf8 will never fail
    String::from_utf8(
        rand::rng()
            .sample_iter(Alphanumeric)
            .take(32)
            .collect(),
    )
    .expect("Alphanumeric should always produce valid UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_secret() {
        let secret = generate_secret();
        
        // Check length
        assert_eq!(secret.len(), 32);
        
        // Check that all characters are alphanumeric
        assert!(secret.chars().all(|c| c.is_ascii_alphanumeric()));
        
        // Generate multiple secrets and ensure they're different
        let secret2 = generate_secret();
        assert_ne!(secret, secret2);
    }

    #[test]
    fn test_generate_secret_is_valid_utf8() {
        // Generate multiple secrets to ensure they're all valid UTF-8
        for _ in 0..100 {
            let secret = generate_secret();
            assert!(secret.is_ascii());
            assert_eq!(secret.len(), 32);
        }
    }
}
