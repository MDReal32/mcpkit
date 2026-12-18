use std::time::Duration;

use reqwest::blocking::Client;
use usemcpkit_upstream::{McpSession, UpstreamClient, UpstreamError};

use super::mcp_answer::McpAnswer;
use crate::definitions::REQUEST_TIMEOUT_SECONDS;
use crate::log::{LogLevel, log_event};

/// How the MCP server at a url answered a token, or why it did not list its tools, which is also logged, since the host
/// may then get its tools another way.
pub fn answers_mcp(http: &Client, url: &str, token: &str) -> Result<McpAnswer, UpstreamError> {
    let timeout = Duration::from_secs(REQUEST_TIMEOUT_SECONDS);
    let listed = UpstreamClient::open(http, url, token, timeout).and_then(|mut client| {
        client.list_tools()?;
        Ok(McpAnswer {
            server_version: client.server_version().map(String::from),
        })
    });
    if let Err(error) = &listed {
        log_event(LogLevel::Info, None, &format!("{url} did not list its tools: {error}"));
    }
    listed
}
