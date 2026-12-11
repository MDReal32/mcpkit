/// The name the MCP server gives itself.
pub const SERVER_NAME: &str = "UseMCPKit";

/// The protocol version answered when the client asks for none.
pub const DEFAULT_PROTOCOL_VERSION: &str = "2025-06-18";

/// JSON-RPC: the method does not exist.
pub const METHOD_NOT_FOUND: i64 = -32601;

/// JSON-RPC: the parameters are not valid.
pub const INVALID_PARAMS: i64 = -32602;

/// JSON-RPC: the message is not valid JSON.
pub const PARSE_ERROR: i64 = -32700;

/// The tool that lists the tools of a server.
pub const SEARCH_TOOL: &str = "search";

/// The tool that calls a tool of a server.
pub const EXECUTE_TOOL: &str = "execute";
