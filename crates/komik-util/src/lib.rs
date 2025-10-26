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
