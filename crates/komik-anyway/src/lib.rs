mod axum;
mod error;

#[macro_export]
macro_rules! bail {
    (type = $type:expr, $msg:expr) => {
        return Err($crate::Error::msg($msg).with_type($type));
    };
    ($msg:expr) => {
        return Err($crate::Error::msg($msg).with_type($crate::ErrorType::InternalError));
    };
}

pub use error::*;
pub type Result<T> = std::result::Result<T, Error>;
