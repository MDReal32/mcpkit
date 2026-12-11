use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;

use crate::checked::checked;
use crate::consts::CLIENT_NAME;
use crate::{AuthError, RegisteredClient};

#[derive(Deserialize)]
struct RegistrationResponse {
    client_id: String,
}

/// Registers usemcpkit as a public client for one redirect uri (RFC 7591).
pub fn register_client(
    http: &Client,
    registration_endpoint: &str,
    redirect_uri: &str,
) -> Result<RegisteredClient, AuthError> {
    let body = json!({
        "client_name": CLIENT_NAME,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    let response = http.post(registration_endpoint).json(&body).send()?;
    let registration: RegistrationResponse = checked(response, registration_endpoint)?.json()?;
    Ok(RegisteredClient {
        client_id: registration.client_id,
    })
}
