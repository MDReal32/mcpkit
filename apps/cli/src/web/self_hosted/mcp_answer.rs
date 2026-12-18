/// A host's MCP server that listed its tools for a token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAnswer {
    /// The version the server gave of itself, which is the host's for GitLab.
    pub server_version: Option<String>,
}
