use std::thread;
use std::time::{Duration, Instant};

use usemcpkit_auth::StoredToken;
use usemcpkit_manifest::ServerDefinition;

use crate::consts::{CONNECT_POLL_MILLISECONDS, CONNECT_WAIT_SECONDS};
use crate::web::{LogLevel, log_event};

use super::ensure_web_app::ensure_web_app;
use super::gateway::Gateway;
use super::open_browser::open_browser;
use super::request_connect_url::request_connect_url;
use super::serve_error::ServeError;

/// Opens the sign-in of a server in the browser and waits until a new token is saved. `previous` is the access token
/// that is being replaced, if any.
pub fn connect_server(
    gateway: &Gateway,
    definition: &ServerDefinition,
    previous: Option<&str>,
) -> Result<StoredToken, ServeError> {
    let name = definition.name.as_str();
    let wait_seconds = definition.sign_in_seconds().unwrap_or(CONNECT_WAIT_SECONDS);
    ensure_web_app(gateway);
    let url = request_connect_url(gateway, name)?;
    match open_browser(&url) {
        Ok(()) => log_event(
            LogLevel::Info,
            Some(name),
            "not connected: the sign-in is open in the browser",
        ),
        Err(error) => log_event(
            LogLevel::Warn,
            Some(name),
            &format!("could not open the browser ({error}); open this url to sign in: {url}"),
        ),
    }
    let deadline = Instant::now() + Duration::from_secs(wait_seconds);
    while Instant::now() < deadline {
        if let Some(token) = gateway.web.store.token(name)?
            && Some(token.access_token.as_str()) != previous
        {
            return Ok(token);
        }
        thread::sleep(Duration::from_millis(CONNECT_POLL_MILLISECONDS));
    }
    Err(ServeError::Connect(format!(
        "{name} is not connected: the sign-in was not finished in {wait_seconds} seconds. Try again."
    )))
}
