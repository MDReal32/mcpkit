use usemcpkit_auth::{AuthError, StoredToken, TokenRefresh, discover, refresh_token, unix_now};
use usemcpkit_manifest::{Connect, ServerDefinition};

use super::gateway::Gateway;
use super::serve_error::ServeError;

/// Trades the refresh token of a saved token for a new access token and saves it.
pub fn refresh_stored(
    gateway: &Gateway,
    definition: &ServerDefinition,
    token: &StoredToken,
) -> Result<StoredToken, ServeError> {
    let Connect::Remote { url } = &definition.connect;
    let refresh = token
        .refresh_token
        .as_deref()
        .ok_or(AuthError::Unsupported("a refresh token"))?;
    let web = &gateway.web;
    let discovery = discover(&web.http, url)?;
    let client = web
        .store
        .client(&discovery.server.issuer)?
        .ok_or(AuthError::Unsupported("a registered client"))?;
    let renewed = refresh_token(
        &web.http,
        &TokenRefresh {
            token_endpoint: &discovery.server.token_endpoint,
            client_id: &client.client_id,
            refresh_token: refresh,
            resource: &discovery.resource,
        },
        unix_now(),
    )?;
    web.store.save_token(&definition.name, renewed.clone())?;
    Ok(renewed)
}
