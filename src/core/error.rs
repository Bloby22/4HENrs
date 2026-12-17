//! Error type shared by the whole toolkit.

use std::fmt;

/// Convenience alias used across ps4rs.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong while inspecting user data.
#[derive(Debug)]
pub enum Error {
    /// Input did not match the expected format.
    InvalidFormat(String),
    /// A file was shorter than the structure being parsed.
    Truncated { needed: usize, got: usize },
    /// Underlying I/O failure.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat(msg) => write!(f, "invalid format: {msg}"),
            Self::Truncated { needed, got } => {
                write!(f, "truncated input: need {needed} bytes, got {got}")
            }
            Self::Io(err) => write!(f, "io error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
