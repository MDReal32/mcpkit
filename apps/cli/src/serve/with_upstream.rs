use std::time::Duration;

use usemcpkit_manifest::{Connect, ServerDefinition};
use usemcpkit_upstream::{UpstreamClient, UpstreamError};

use crate::consts::REQUEST_TIMEOUT_SECONDS;

use super::gateway::Gateway;
use super::renewed_token::renewed_token;
use super::serve_error::ServeError;
use super::usable_token::usable_token;

/// Runs work against a server over an open session. The sign-in or the refresh happens first when needed, and once
/// more when the server refuses the token.
pub fn with_upstream<T>(
    gateway: &Gateway,
    definition: &ServerDefinition,
    work: impl Fn(&mut UpstreamClient) -> Result<T, UpstreamError>,
) -> Result<T, ServeError> {
    let Connect::Remote { url } = &definition.connect;
    let timeout = Duration::from_secs(definition.request_seconds().unwrap_or(REQUEST_TIMEOUT_SECONDS));
    let token = usable_token(gateway, definition)?;
    let attempt = |access_token: &str| -> Result<T, UpstreamError> {
        let mut client = UpstreamClient::open(&gateway.web.http, url, access_token, timeout)?;
        work(&mut client)
    };
    match attempt(&token.access_token) {
        Err(UpstreamError::Unauthorized) => {
            let renewed = renewed_token(gateway, definition, &token)?;
            Ok(attempt(&renewed.access_token)?)
        }
        other => Ok(other?),
    }
}
