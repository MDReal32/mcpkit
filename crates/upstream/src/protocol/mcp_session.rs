use serde_json::{Value, json};

use super::consts::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::UpstreamError;

/// An open connection to an MCP server, whatever carries the messages.
pub trait McpSession {
    /// Sends a request and returns its result.
    fn request(&mut self, method: &str, params: Value) -> Result<Value, UpstreamError>;

    /// Sends a notification, which gets no answer.
    fn notify(&mut self, method: &str) -> Result<(), UpstreamError>;

    /// Opens the session: sends `initialize`, then the `initialized` notification, and returns what `initialize`
    /// answered.
    fn handshake(&mut self) -> Result<Value, UpstreamError> {
        let initialized = self.request(
            "initialize",
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": { "name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION") },
            }),
        )?;
        self.notify("notifications/initialized")?;
        Ok(initialized)
    }

    /// Every tool the server lists, following the pages.
    fn list_tools(&mut self) -> Result<Vec<Value>, UpstreamError> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = cursor
                .as_ref()
                .map_or_else(|| json!({}), |cursor| json!({ "cursor": cursor }));
            let page = self.request("tools/list", params)?;
            if let Some(Value::Array(found)) = page.get("tools") {
                tools.extend(found.iter().cloned());
            }
            cursor = page.get("nextCursor").and_then(Value::as_str).map(String::from);
            if cursor.is_none() {
                return Ok(tools);
            }
        }
    }

    /// Calls one tool and returns its result as the server sent it.
    fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value, UpstreamError> {
        self.request("tools/call", json!({ "name": name, "arguments": arguments }))
    }
}
