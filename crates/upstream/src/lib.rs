//! A client for remote MCP servers over Streamable HTTP: open a session, list tools, call a tool.

mod session;
mod upstream_error;

pub use session::UpstreamClient;
pub use upstream_error::UpstreamError;
