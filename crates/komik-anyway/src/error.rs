use std::fmt::{self, Debug, Display, Formatter};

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

impl Display for Error {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        <eyre::Report as Display>::fmt(self.error(), f)
    }
}
