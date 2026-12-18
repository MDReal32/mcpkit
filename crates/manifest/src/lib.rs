//! The server definition format: what a server is, as data.

mod check;
mod definition;
mod manifest_error;
mod toml;
mod version;

pub use check::is_valid_name;
pub use definition::{
    Auth, Connect, LocalProgram, Permissions, SelfHostedProduct, ServerDefinition, Timeouts, TokenPage,
};
pub use manifest_error::ManifestError;
pub use toml::{parse_definition, to_toml};
pub use version::version_numbers;
