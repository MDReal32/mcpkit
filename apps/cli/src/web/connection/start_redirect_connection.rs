use usemcpkit_auth::{build_authorization_request, discover};

use super::dcr_client_id::dcr_client_id;
use super::pending_connection::PendingConnection;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Starts a sign-in that returns the user to this app with a code, and returns the url the user must open. The client
/// is the definition's application when it has one, otherwise one registered with dynamic client registration.
pub fn start_redirect_connection(
    app: &WebApp,
    name: &str,
    url: &str,
    app_client: Option<&str>,
) -> Result<String, WebError> {
    let discovery = discover(&app.http, url)?;
    let redirect_uri = app.redirect_uri();
    let client_id = match app_client {
        Some(client_id) => String::from(client_id),
        None => dcr_client_id(app, &discovery.server, &redirect_uri)?,
    };
    let request = build_authorization_request(
        &discovery.server,
        &client_id,
        &redirect_uri,
        &discovery.resource,
        &discovery.scopes,
    )?;
    app.pending
        .lock()
        .expect("the pending sign-ins lock is poisoned")
        .insert(
            request.state.clone(),
            PendingConnection {
                server: String::from(name),
                token_endpoint: discovery.server.token_endpoint,
                client_id,
                redirect_uri,
                issuer: discovery.server.issuer,
                iss_required: discovery.server.authorization_response_iss_parameter_supported,
                verifier: request.verifier,
                resource: discovery.resource,
            },
        );
    log_event(LogLevel::Info, Some(name), "sign-in started");
    Ok(request.url)
}
