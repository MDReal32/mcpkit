/// What a host answered when it was checked with a personal access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbedHost {
    pub version: String,
    /// The host's own MCP server answered the token.
    pub mcp: bool,
}
