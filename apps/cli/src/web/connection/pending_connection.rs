/// A sign-in that was started and waits for the user to come back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingConnection {
    pub server: String,
    pub token_endpoint: String,
    pub client_id: String,
    pub redirect_uri: String,
    /// The issuer the sign-in was started with, which the redirect must name in `iss`.
    pub issuer: String,
    /// Whether the authorization server promised to send `iss`.
    pub iss_required: bool,
    pub verifier: String,
    pub resource: String,
}
