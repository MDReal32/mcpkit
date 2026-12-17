use serde::{Deserialize, Serialize};

/// How a user signs in to a server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Auth {
    /// OAuth with dynamic client registration (RFC 7591).
    Dcr,
    /// OAuth device authorization grant (RFC 8628) with a client registered by hand.
    DeviceFlow {
        /// The client id of the registered application.
        client_id: String,
    },
}

impl Auth {
    /// The short name of the method, as shown to the user.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Dcr => "OAuth (DCR)",
            Self::DeviceFlow { .. } => "OAuth (device flow)",
        }
    }
}
