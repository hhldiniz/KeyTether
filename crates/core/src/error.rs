use std::{fmt, io};

/// Errors returned by [`Keyboard`](crate::Keyboard).
#[derive(Debug)]
pub enum Error {
    /// The key code is not a known key or modifier.
    UnknownKey(String),
    /// Writing a report to the device failed.
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownKey(code) => write!(f, "unknown key code: {code}"),
            Error::Io(err) => write!(f, "failed to send keyboard report: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::UnknownKey(_) => None,
            Error::Io(err) => Some(err),
        }
    }
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Error::Io(err)
    }
}
