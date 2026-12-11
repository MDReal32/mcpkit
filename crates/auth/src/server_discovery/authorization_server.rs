use serde::Deserialize;

/// The authorization server metadata (RFC 8414) that the sign-in needs.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AuthorizationServer {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub registration_endpoint: Option<String>,
    /// Whether the server adds `iss` to its redirect (RFC 9207).
    #[serde(default)]
    pub authorization_response_iss_parameter_supported: bool,
}
