/// The protocol version usemcpkit asks for when it opens a session with an MCP server.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// The name usemcpkit gives an MCP server when it introduces itself.
pub const CLIENT_NAME: &str = "UseMCPKit";

/// The header that carries the session id of a Streamable HTTP session.
pub const SESSION_HEADER: &str = "Mcp-Session-Id";

/// The header that carries the protocol version after the session is open.
pub const VERSION_HEADER: &str = "MCP-Protocol-Version";

/// The content type of a server-sent events answer.
pub const EVENT_STREAM: &str = "text/event-stream";
