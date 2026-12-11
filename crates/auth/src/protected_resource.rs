use serde::Deserialize;

/// The OAuth protected resource metadata of an MCP server (RFC 9728).
#[derive(Debug, Deserialize)]
pub struct ProtectedResource {
    pub resource: String,
    pub authorization_servers: Vec<String>,
    #[serde(default)]
    pub scopes_supported: Vec<String>,
}
