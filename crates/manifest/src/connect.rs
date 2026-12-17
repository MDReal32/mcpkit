use serde::{Deserialize, Serialize};

/// How the core reaches a server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(discriminant_case = "snake_case"))]
pub enum Connect {
    /// A server that is already running and reached over HTTP.
    Remote {
        /// The MCP endpoint.
        url: String,
    },
}
