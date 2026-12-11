use reqwest::blocking::Client;
use serde::Deserialize;

use crate::checked::checked;
use crate::registration_body::registration_body;
use crate::{AuthError, ClientDetails, RegisteredClient};

#[derive(Deserialize)]
struct RegistrationResponse {
    client_id: String,
}

/// Registers usemcpkit as a public client for one redirect uri (RFC 7591).
pub fn register_client(
    http: &Client,
    registration_endpoint: &str,
    redirect_uri: &str,
    details: &ClientDetails,
) -> Result<RegisteredClient, AuthError> {
    let body = registration_body(redirect_uri, details);
    let response = http.post(registration_endpoint).json(&body).send()?;
    let registration: RegistrationResponse = checked(response, registration_endpoint)?.json()?;
    Ok(RegisteredClient {
        client_id: registration.client_id,
    })
}
