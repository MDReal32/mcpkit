use std::time::Duration;

use reqwest::blocking::{Client, RequestBuilder, Response};
use serde_json::{Value, json};

use super::consts::{EVENT_STREAM, SESSION_HEADER, VERSION_HEADER};
use super::message_for::message_for;
use crate::{McpSession, UpstreamError};

/// One Streamable HTTP session with a remote MCP server.
#[derive(Debug)]
pub struct UpstreamClient {
    http: Client,
    url: String,
    token: String,
    session: Option<String>,
    version: Option<String>,
    server_version: Option<String>,
    timeout: Duration,
    next_id: u64,
}

impl UpstreamClient {
    /// Opens a session: sends `initialize`, then the `initialized` notification.
    pub fn open(http: &Client, url: &str, token: &str, timeout: Duration) -> Result<Self, UpstreamError> {
        let mut client = Self {
            http: http.clone(),
            url: String::from(url),
            token: String::from(token),
            session: None,
            version: None,
            server_version: None,
            timeout,
            next_id: 1,
        };
        let initialized = client.handshake()?;
        client.version = initialized
            .get("protocolVersion")
            .and_then(Value::as_str)
            .map(String::from);
        client.server_version = initialized
            .pointer("/serverInfo/version")
            .and_then(Value::as_str)
            .map(String::from);
        Ok(client)
    }

    /// The version the server gave of itself in `initialize`, if any.
    pub fn server_version(&self) -> Option<&str> {
        self.server_version.as_deref()
    }

    fn send(&self, body: &Value) -> Result<Response, UpstreamError> {
        let response = self.headers(self.http.post(&self.url)).json(body).send()?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(UpstreamError::Unauthorized);
        }
        if !status.is_success() {
            return Err(UpstreamError::Status(status.as_u16()));
        }
        Ok(response)
    }

    fn headers(&self, request: RequestBuilder) -> RequestBuilder {
        let mut request = request
            .timeout(self.timeout)
            .bearer_auth(&self.token)
            .header(reqwest::header::ACCEPT, format!("application/json, {EVENT_STREAM}"));
        if let Some(session) = &self.session {
            request = request.header(SESSION_HEADER, session);
        }
        if let Some(version) = &self.version {
            request = request.header(VERSION_HEADER, version);
        }
        request
    }
}

impl McpSession for UpstreamClient {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, UpstreamError> {
        let id = self.next_id;
        self.next_id += 1;
        let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let response = self.send(&body)?;
        let event_stream = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with(EVENT_STREAM));
        if let Some(session) = response
            .headers()
            .get(SESSION_HEADER)
            .and_then(|value| value.to_str().ok())
        {
            self.session = Some(String::from(session));
        }
        message_for(&response.text()?, event_stream, id)
    }

    fn notify(&mut self, method: &str) -> Result<(), UpstreamError> {
        self.send(&json!({ "jsonrpc": "2.0", "method": method })).map(|_| ())
    }
}
