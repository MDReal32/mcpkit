use usemcpkit_auth::{CodeExchange, exchange_code, unix_now};

use super::check_issuer::check_issuer;
use super::finish_connection::CallbackQuery;
use super::pending_connection::PendingConnection;
use super::web_app::WebApp;
use super::web_error::WebError;

/// Checks the issuer, trades the code for a token and saves it.
pub fn complete_connection(app: &WebApp, pending: &PendingConnection, query: &CallbackQuery) -> Result<(), WebError> {
    check_issuer(pending, query.iss.as_deref())?;
    if let Some(error) = &query.error {
        let message = query.error_description.as_deref().unwrap_or(error);
        return Err(WebError::Denied(String::from(message)));
    }
    let code = query.code.as_deref().ok_or(WebError::MissingParameter("code"))?;
    let exchange = CodeExchange {
        token_endpoint: &pending.token_endpoint,
        client_id: &pending.client_id,
        redirect_uri: &pending.redirect_uri,
        code,
        verifier: &pending.verifier,
        resource: &pending.resource,
    };
    let token = exchange_code(&app.http, &exchange, unix_now())?;
    app.store.save_token(&pending.server, token)?;
    Ok(())
}
