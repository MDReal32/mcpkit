//! The server definition format: what a server is, as data.

mod auth;
mod connect;
mod manifest_error;
mod parse_definition;
mod permissions;
mod server_definition;
mod timeouts;

pub use auth::Auth;
pub use connect::Connect;
pub use manifest_error::ManifestError;
pub use parse_definition::parse_definition;
pub use permissions::Permissions;
pub use server_definition::ServerDefinition;
pub use timeouts::Timeouts;
