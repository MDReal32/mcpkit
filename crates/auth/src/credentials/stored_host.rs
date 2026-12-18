use serde::{Deserialize, Serialize};

/// A self-hosted product the user added: its host, the personal access token it accepted, the version it reported and
/// whether its own MCP server answered that token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredHost {
    /// The host, with a context path when it has one (`jira.cybernet.az`, `example.org/jira`).
    pub host: String,
    pub token: String,
    pub version: String,
    /// The host's own MCP server answered the token, so its tools come from there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mcp: bool,
}
