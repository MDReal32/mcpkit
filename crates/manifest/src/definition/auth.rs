use serde::{Deserialize, Serialize};

/// How a user signs in to a server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(discriminant_case = "snake_case"))]
pub enum Auth {
    /// OAuth with dynamic client registration (RFC 7591).
    Dcr,
    /// OAuth with PKCE and an application registered by hand, so the consent screen shows its own name.
    OauthApp {
        /// The client id of the registered application. It has no secret.
        #[cfg_attr(feature = "napi", napi(js_name = "clientId"))]
        client_id: String,
    },
    /// OAuth device authorization grant (RFC 8628) with a client registered by hand.
    DeviceFlow {
        /// The client id of the registered application.
        #[cfg_attr(feature = "napi", napi(js_name = "clientId"))]
        client_id: String,
        /// Where the code the user enters is requested.
        #[cfg_attr(feature = "napi", napi(js_name = "deviceAuthorizationEndpoint"))]
        device_authorization_endpoint: String,
        /// Where the token is requested while the user approves.
        #[cfg_attr(feature = "napi", napi(js_name = "tokenEndpoint"))]
        token_endpoint: String,
        /// The scopes asked for. Empty means none are asked for.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        scopes: Vec<String>,
    },
}

impl Auth {
    /// The short name of the method, as shown to the user.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Dcr => "OAuth (DCR)",
            Self::OauthApp { .. } => "OAuth (app)",
            Self::DeviceFlow { .. } => "OAuth (device flow)",
        }
    }
}
