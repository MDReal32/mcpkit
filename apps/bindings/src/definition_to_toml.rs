use napi::{Error, Result};
use napi_derive::napi;
use usemcpkit_manifest::{ServerDefinition, to_toml};

/// Checks a server definition with the rules of the Rust core and writes it as the TOML the binary embeds.
#[napi]
pub fn definition_to_toml(definition: ServerDefinition) -> Result<String> {
    to_toml(&definition).map_err(|error| Error::from_reason(error.to_string()))
}
