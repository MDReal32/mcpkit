use std::time::Duration;

use usemcpkit_upstream::{McpSession, UpstreamClient, UpstreamError};

use crate::definitions::REQUEST_TIMEOUT_SECONDS;
use crate::serve::sites::SiteTarget;
use crate::serve::{Gateway, ServeError};

/// Runs work against the MCP server of a self-hosted host, with the site's personal access token.
pub fn with_host_mcp<T>(
    gateway: &Gateway,
    site: &SiteTarget,
    url: &str,
    work: impl Fn(&mut dyn McpSession) -> Result<T, UpstreamError>,
) -> Result<T, ServeError> {
    let timeout = Duration::from_secs(site.definition.request_seconds().unwrap_or(REQUEST_TIMEOUT_SECONDS));
    let mut client = UpstreamClient::open(&gateway.web.http, url, &site.host.token, timeout)?;
    Ok(work(&mut client)?)
}
