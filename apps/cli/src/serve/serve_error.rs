use std::error::Error;
use std::fmt::{Display, Formatter, Result};

use usemcpkit_auth::AuthError;
use usemcpkit_upstream::UpstreamError;

use crate::runtime::RuntimeError;

/// Why a tool call could not be answered.
#[derive(Debug)]
pub enum ServeError {
    Auth(AuthError),
    Upstream(UpstreamError),
    /// The local program of a self-hosted site could not be installed.
    Runtime(RuntimeError),
    /// The `server` argument names no server. Holds what was named and the names that exist.
    UnknownServer {
        name: String,
        known: String,
    },
    /// The sign-in could not be started or did not finish.
    Connect(String),
    /// A self-hosted site could not be added from the code.
    AddSite(String),
}

impl Display for ServeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Auth(error) => write!(formatter, "{error}"),
            Self::Upstream(error) => write!(formatter, "{error}"),
            Self::Runtime(error) => write!(formatter, "{error}"),
            Self::UnknownServer { name, known } => {
                write!(formatter, "no server named \"{name}\"; known servers: {known}")
            }
            Self::Connect(message) | Self::AddSite(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for ServeError {}

impl From<AuthError> for ServeError {
    fn from(error: AuthError) -> Self {
        Self::Auth(error)
    }
}

impl From<RuntimeError> for ServeError {
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

impl From<UpstreamError> for ServeError {
    fn from(error: UpstreamError) -> Self {
        Self::Upstream(error)
    }
}
