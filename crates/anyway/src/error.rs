use std::fmt;

#[derive(Debug, Copy, Clone)]
pub enum ErrorType {
    BadRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    InternalError,
}

#[derive(Debug)]
pub struct Error {
    pub ty: ErrorType,
    pub inner: eyre::Report,
}

impl Error {
    #[inline]
    #[track_caller]
    pub fn new<E>(ty: ErrorType, err: E) -> Self
    where
        E: Into<eyre::Report>,
    {
        Self {
            ty,
            inner: err.into(),
        }
    }

    #[inline]
    pub const fn error(&self) -> &eyre::Report {
        &self.inner
    }
}

impl<T> From<T> for Error
where
    T: Into<eyre::Report>,
{
    #[inline]
    #[track_caller]
    fn from(value: T) -> Self {
        Self::new(ErrorType::InternalError, value.into())
    }
}

impl fmt::Display for Error {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        <eyre::Report as fmt::Display>::fmt(self.error(), f)
    }
}
