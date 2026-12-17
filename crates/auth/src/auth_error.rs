use std::error::Error;
use std::fmt::{Display, Formatter, Result};
use std::io;

/// Why a step of the sign-in failed.
#[derive(Debug)]
pub enum AuthError {
    /// The request could not be sent or its answer could not be read.
    Http(reqwest::Error),
    /// The server answered with a status that is not a success.
    Status { url: String, status: u16 },
    /// The server does not offer something the sign-in needs.
    Unsupported(&'static str),
    /// The user or the server ended a device sign-in without a token. Holds the error code the server gave.
    DeviceRejected(String),
    /// A value is not usable.
    Invalid(String),
    /// The system could not provide random bytes.
    Random(String),
    /// The credentials file could not be read or written.
    Io(io::Error),
    /// The credentials file is not valid TOML.
    Read(toml::de::Error),
    /// The credentials could not be written as TOML.
    Write(toml::ser::Error),
}

impl Display for AuthError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Http(error) => write!(formatter, "request failed: {error}"),
            Self::Status { url, status } => write!(formatter, "{url} answered {status}"),
            Self::Unsupported(what) => write!(formatter, "the server does not support {what}"),
            Self::DeviceRejected(reason) => write!(formatter, "the sign-in ended without a token: {reason}"),
            Self::Invalid(message) => write!(formatter, "{message}"),
            Self::Random(message) => write!(formatter, "no random bytes: {message}"),
            Self::Io(error) => write!(formatter, "credentials file: {error}"),
            Self::Read(error) => write!(formatter, "credentials file is not valid: {error}"),
            Self::Write(error) => write!(formatter, "credentials could not be saved: {error}"),
        }
    }
}

impl Error for AuthError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Http(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::Status { .. }
            | Self::Unsupported(_)
            | Self::DeviceRejected(_)
            | Self::Invalid(_)
            | Self::Random(_) => None,
        }
    }
}

impl From<reqwest::Error> for AuthError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error)
    }
}

impl From<io::Error> for AuthError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
