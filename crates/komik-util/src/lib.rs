use rand::distr::Alphanumeric;
use rand::Rng;

#[must_use]
#[inline]
pub fn generate_secret() -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .map(char::from)
        .take(32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_secret() {
        let secret = generate_secret();

        assert_eq!(secret.len(), 32);

        assert!(secret.chars().all(|c| c.is_ascii_alphanumeric() && c.is_ascii()));

        let secret2 = generate_secret();
        assert_ne!(secret, secret2);
    }
}
