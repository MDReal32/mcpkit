//! The server definition format: what a server is, as data.

mod check;
mod definition;
mod manifest_error;
mod toml;

pub use definition::{Auth, Connect, Permissions, ServerDefinition, Timeouts};
pub use manifest_error::ManifestError;
pub use toml::{parse_definition, to_toml};
