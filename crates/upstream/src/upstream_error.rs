use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// Why a request to an MCP server failed.
#[derive(Debug)]
pub enum UpstreamError {
    /// The request could not be sent or its answer could not be read.
    Http(reqwest::Error),
    /// The server refused the token.
    Unauthorized,
    /// The server answered with a status that is not a success.
    Status(u16),
    /// The answer is not what the protocol describes.
    Protocol(String),
    /// The server answered with a JSON-RPC error.
    Rpc { code: i64, message: String },
    /// The local program could not be started.
    Program(std::io::Error),
    /// The local program stopped.
    Closed,
    /// The local program did not answer in time.
    Timeout,
}

impl Display for UpstreamError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Http(error) => write!(formatter, "request failed: {error}"),
            Self::Unauthorized => write!(formatter, "the server refused the token"),
            Self::Status(status) => write!(formatter, "the server answered {status}"),
            Self::Protocol(message) => write!(formatter, "unexpected answer: {message}"),
            Self::Rpc { code, message } => write!(formatter, "the server returned error {code}: {message}"),
            Self::Program(error) => write!(formatter, "the local program could not be started: {error}"),
            Self::Closed => write!(formatter, "the local program stopped"),
            Self::Timeout => write!(formatter, "the local program did not answer in time"),
        }
    }
}

impl Error for UpstreamError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Http(error) => Some(error),
            Self::Program(error) => Some(error),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for UpstreamError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error)
    }
}
