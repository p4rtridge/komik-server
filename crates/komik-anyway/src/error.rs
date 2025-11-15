use std::fmt::{self, Debug, Display, Formatter};

type BoxError = Box<dyn std::error::Error + Send + Sync>;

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

    #[must_use]
    #[inline]
    pub const fn with_type(mut self, ty: ErrorType) -> Self {
        self.ty = ty;
        self
    }

    #[inline]
    pub const fn error(&self) -> &eyre::Report {
        &self.inner
    }

    #[inline]
    pub fn msg<M>(msg: M) -> Self
    where
        M: Debug + Display + Send + Sync + 'static,
    {
        eyre::Report::msg(msg).into()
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

impl From<Error> for BoxError {
    #[inline]
    fn from(value: Error) -> Self {
        BoxError::from(value.inner)
    }
}

impl Display for Error {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        <eyre::Report as Display>::fmt(self.error(), f)
    }
}
