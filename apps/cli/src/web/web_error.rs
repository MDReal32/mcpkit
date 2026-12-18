use std::error::Error;
use std::fmt::{Display, Formatter, Result};

use usemcpkit_auth::AuthError;

/// Why the web app could not do what a request asked.
#[derive(Debug)]
pub enum WebError {
    /// A step of the sign-in failed.
    Auth(AuthError),
    /// No server has this name.
    UnknownServer(String),
    /// The redirect carries a state this app did not issue, or one that was already used.
    UnknownState,
    /// The redirect names another issuer than the one the sign-in was started with (RFC 9207).
    IssuerMismatch,
    /// The authorization server promised an `iss` in its redirect and sent none.
    MissingIssuer,
    /// The authorization server sent the user back with an error.
    Denied(String),
    /// The redirect has no code or no state.
    MissingParameter(&'static str),
    /// The code of a device sign-in could not be copied. The sign-in is still running: the user can enter the code.
    Clipboard { reason: String, code: String, url: String },
    /// The server signs in with a method this app cannot run yet.
    UnsupportedAuth(&'static str),
    /// The request asks for something this app cannot do as it is: the message says why.
    BadRequest(String),
    /// No self-hosted site (or product of one) has this name.
    UnknownSite(String),
    /// No add form is open with this session id.
    UnknownFormSession,
    /// A self-hosted host could not be reached or did not answer as expected.
    Host { host: String, reason: String },
    /// A self-hosted host did not accept the personal access token.
    TokenRefused(String),
    /// A self-hosted host's own MCP server is turned off, and the token cannot read its REST API either.
    McpTurnedOff(String),
    /// A self-hosted host runs a version that nothing serves the tools of.
    UnsupportedVersion {
        host: String,
        product: String,
        version: String,
        needed: String,
    },
    /// The rows could not be written as JSON.
    Json(serde_json::Error),
}

impl Display for WebError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Auth(error) => write!(formatter, "{error}"),
            Self::UnknownServer(name) => write!(formatter, "no server is called {name}"),
            Self::UnknownState => write!(
                formatter,
                "this sign-in was not started here, or it was already finished"
            ),
            Self::IssuerMismatch => write!(formatter, "the redirect comes from another authorization server"),
            Self::MissingIssuer => write!(
                formatter,
                "the redirect does not say which authorization server it comes from"
            ),
            Self::Denied(message) => write!(formatter, "the sign-in was not completed: {message}"),
            Self::MissingParameter(name) => write!(formatter, "the redirect has no {name}"),
            Self::Clipboard { reason, code, url } => write!(
                formatter,
                "the code could not be copied ({reason}); enter the code {code} at {url} and approve the sign-in"
            ),
            Self::UnsupportedAuth(label) => write!(formatter, "signing in with {label} is not available yet"),
            Self::BadRequest(message) => write!(formatter, "{message}"),
            Self::UnknownSite(name) => write!(formatter, "nothing is added as {name}"),
            Self::UnknownFormSession => write!(formatter, "this add form is not open anymore"),
            Self::Host { host, reason } => write!(formatter, "{host} could not be reached: {reason}"),
            Self::TokenRefused(host) => write!(formatter, "{host} did not accept the personal access token"),
            Self::McpTurnedOff(host) => write!(
                formatter,
                "{host}'s MCP server is most likely disabled by its admin. Ask your admin to enable it, or use the OpenAPI alternative: create a classic token."
            ),
            Self::UnsupportedVersion {
                host,
                product,
                version,
                needed,
            } => write!(
                formatter,
                "{host} runs {product} {version}. Ask your admin to upgrade {product} to at least {needed}."
            ),
            Self::Json(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for WebError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Auth(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::UnknownServer(_)
            | Self::UnknownState
            | Self::IssuerMismatch
            | Self::MissingIssuer
            | Self::Denied(_)
            | Self::MissingParameter(_)
            | Self::UnsupportedAuth(_)
            | Self::Clipboard { .. }
            | Self::BadRequest(_)
            | Self::UnknownSite(_)
            | Self::UnknownFormSession
            | Self::Host { .. }
            | Self::TokenRefused(_)
            | Self::McpTurnedOff(_)
            | Self::UnsupportedVersion { .. } => None,
        }
    }
}

impl From<AuthError> for WebError {
    fn from(error: AuthError) -> Self {
        Self::Auth(error)
    }
}

impl From<serde_json::Error> for WebError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}
