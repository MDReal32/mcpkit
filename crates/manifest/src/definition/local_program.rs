use serde::{Deserialize, Serialize};

/// A Python package that serves MCP over stdio, installed with usemcpkit's own uv and run as a separate process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(object))]
pub struct LocalProgram {
    /// The package on PyPI.
    pub package: String,
    /// The pinned version of the package.
    pub version: String,
    /// The command the package installs.
    pub executable: String,
    /// The environment variable that gets the url of the host.
    pub url_variable: String,
    /// The environment variable that gets the personal access token.
    pub token_variable: String,
}
