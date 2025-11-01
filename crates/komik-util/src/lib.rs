use rand::distr::Alphanumeric;
use rand::Rng;

#[must_use]
#[inline]
pub fn generate_secret() -> String {
    // SAFETY: Alphanumeric samples are always valid ASCII characters
    unsafe {
        String::from_utf8_unchecked(
            rand::rng()
                .sample_iter(Alphanumeric)
                .take(32)
                .collect(),
        )
    }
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
        // Generate many secrets to ensure they're all valid UTF-8
        for _ in 0..1000 {
            let secret = generate_secret();
            assert!(secret.is_ascii());
            assert_eq!(secret.len(), 32);
        }
    }
}
