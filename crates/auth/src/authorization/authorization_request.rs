use url::Url;

use super::random_token::random_token;
use crate::{AuthError, AuthorizationServer, Pkce};

/// The url to send the user to, with the secrets that must come back with the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationRequest {
    pub url: String,
    pub state: String,
    pub verifier: String,
}

/// Builds the authorization url: code flow with PKCE S256, the resource indicator (RFC 8707) and the scopes.
pub fn build_authorization_request(
    server: &AuthorizationServer,
    client_id: &str,
    redirect_uri: &str,
    resource: &str,
    scopes: &[String],
) -> Result<AuthorizationRequest, AuthError> {
    let pkce = Pkce::generate()?;
    let state = random_token()?;
    let mut url = Url::parse(&server.authorization_endpoint)
        .map_err(|error| AuthError::Invalid(format!("{} is not a url: {error}", server.authorization_endpoint)))?;
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("state", &state)
            .append_pair("code_challenge", &pkce.challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("resource", resource);
        if !scopes.is_empty() {
            query.append_pair("scope", &scopes.join(" "));
        }
    }
    Ok(AuthorizationRequest {
        url: url.to_string(),
        state,
        verifier: pkce.verifier,
    })
}
