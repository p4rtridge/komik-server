mod axum;
mod error;

#[macro_export]
macro_rules! error {
    (type = $type:expr, $msg:expr) => {
        return Err($crate::Error::new($type, $msg));
    };
    ($msg:expr) => {
        return Err($crate::Error::new($crate::ErrorType::InternalError, $msg));
    };
}

pub use error::*;
pub type Result<T> = std::result::Result<T, Error>;
