use usemcpkit_auth::{AuthError, StoredToken, TokenRefresh, discover, refresh_token, unix_now};
use usemcpkit_manifest::{Auth, Connect, ServerDefinition};

use crate::serve::{Gateway, ServeError};

/// Trades the refresh token of a saved token for a new access token and saves it. The token is refreshed by the client
/// it was issued to; a token saved before that was kept uses the definition's application, or the client registered
/// now.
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
    let client_id = match (&token.client_id, &definition.auth) {
        (Some(client_id), _) => client_id.clone(),
        (None, Auth::OauthApp { client_id }) => client_id.clone(),
        (None, _) => {
            web.store
                .client(&discovery.server.issuer)?
                .ok_or(AuthError::Unsupported("a registered client"))?
                .client_id
        }
    };
    let renewed = refresh_token(
        &web.http,
        &TokenRefresh {
            token_endpoint: &discovery.server.token_endpoint,
            client_id: &client_id,
            refresh_token: refresh,
            resource: &discovery.resource,
        },
        unix_now(),
    )?;
    web.store.save_token(&definition.name, renewed.clone())?;
    Ok(renewed)
}
