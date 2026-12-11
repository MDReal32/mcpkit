//! A client for remote MCP servers over Streamable HTTP: open a session, list tools, call a tool.

mod consts;
mod message_for;
mod upstream_client;
mod upstream_error;

pub use upstream_client::UpstreamClient;
pub use upstream_error::UpstreamError;
