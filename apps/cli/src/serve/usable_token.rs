use usemcpkit_auth::{StoredToken, unix_now};
use usemcpkit_manifest::ServerDefinition;

use super::connect_server::connect_server;
use super::gateway::Gateway;
use super::renewed_token::renewed_token;
use super::serve_error::ServeError;

/// A token that can be used now: the saved one, a renewed one, or one from a new sign-in when there is none.
pub fn usable_token(gateway: &Gateway, definition: &ServerDefinition) -> Result<StoredToken, ServeError> {
    match gateway.web.store.token(&definition.name)? {
        Some(token) if !token.needs_renewal(unix_now()) => Ok(token),
        Some(token) => renewed_token(gateway, definition, &token),
        None => connect_server(gateway, definition, None),
    }
}
