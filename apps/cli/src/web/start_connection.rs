use usemcpkit_auth::{AuthError, StoredClient, build_authorization_request, discover, register_client};
use usemcpkit_manifest::{Auth, Connect};

use super::log_event::log_event;
use super::log_level::LogLevel;
use super::pending_connection::PendingConnection;
use super::web_app::WebApp;
use super::web_error::WebError;

/// Starts the sign-in of a server and returns the url the user must open.
pub fn start_connection(app: &WebApp, name: &str) -> Result<String, WebError> {
    let definition = app
        .definitions
        .iter()
        .find(|definition| definition.name == name)
        .ok_or_else(|| WebError::UnknownServer(String::from(name)))?;
    let Connect::Remote { url } = &definition.connect;
    let Auth::Dcr = definition.auth else {
        return Err(WebError::UnsupportedAuth(definition.auth.label()));
    };

    let discovery = discover(&app.http, url)?;
    let registration_endpoint = discovery
        .server
        .registration_endpoint
        .as_deref()
        .ok_or(AuthError::Unsupported("dynamic client registration"))?;
    let redirect_uri = app.redirect_uri();
    let client_id = match app.store.client(&discovery.server.issuer)? {
        Some(client) if client.redirect_uri == redirect_uri && client.details == app.client_details => client.client_id,
        _ => {
            let registered = register_client(
                &app.http,
                registration_endpoint,
                &redirect_uri,
                app.client_details.as_ref(),
            )?;
            app.store.save_client(
                &discovery.server.issuer,
                StoredClient {
                    client_id: registered.client_id.clone(),
                    redirect_uri: redirect_uri.clone(),
                    details: app.client_details.clone(),
                },
            )?;
            registered.client_id
        }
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
