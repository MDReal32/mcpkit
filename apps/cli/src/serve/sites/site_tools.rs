use usemcpkit_manifest::LocalProgram;

/// What serves the tools of a self-hosted site.
#[derive(Debug, Clone)]
pub enum SiteTools<'a> {
    /// The host's own MCP server, at this url, with the site's token.
    Mcp(String),
    /// The product's local program, run with the site's host and token.
    Local(&'a LocalProgram),
}
