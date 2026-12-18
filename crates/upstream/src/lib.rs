//! A client for MCP servers: remote ones over Streamable HTTP, and local programs over stdio. Open a session, list
//! tools, call a tool.

mod local;
mod protocol;
mod session;
mod upstream_error;

pub use local::LocalClient;
pub use protocol::McpSession;
pub use session::UpstreamClient;
pub use upstream_error::UpstreamError;
