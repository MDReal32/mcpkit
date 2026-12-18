use usemcpkit_auth::{AuthError, AuthorizationServer, StoredClient, register_client};

use crate::web::{WebApp, WebError};

/// The client registered with an authorization server for this app's redirect uri: the saved one while it still
/// matches, otherwise a new registration (RFC 7591), which is saved.
pub fn dcr_client_id(app: &WebApp, server: &AuthorizationServer, redirect_uri: &str) -> Result<String, WebError> {
    let registration_endpoint = server
        .registration_endpoint
        .as_deref()
        .ok_or(AuthError::Unsupported("dynamic client registration"))?;
    if let Some(client) = app.store.client(&server.issuer)?
        && client.redirect_uri == redirect_uri
        && client.details == app.client_details
    {
        return Ok(client.client_id);
    }
    let registered = register_client(
        &app.http,
        registration_endpoint,
        redirect_uri,
        app.client_details.as_ref(),
    )?;
    app.store.save_client(
        &server.issuer,
        StoredClient {
            client_id: registered.client_id.clone(),
            redirect_uri: String::from(redirect_uri),
            details: app.client_details.clone(),
        },
    )?;
    Ok(registered.client_id)
}
