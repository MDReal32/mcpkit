use usemcpkit_auth::StoredToken;
use usemcpkit_manifest::{Auth, ServerDefinition};

use crate::log::{LogLevel, log_event};

use super::refresh_stored::refresh_stored;
use crate::serve::sign_in::connect_server;
use crate::serve::{Gateway, ServeError};

/// A new token for a server whose token is no longer good: refreshed when it can be, otherwise through a new sign-in.
pub fn renewed_token(
    gateway: &Gateway,
    definition: &ServerDefinition,
    old: &StoredToken,
) -> Result<StoredToken, ServeError> {
    let redirect_sign_in = matches!(definition.auth, Auth::Dcr | Auth::OauthApp { .. });
    if old.refresh_token.is_some() && redirect_sign_in {
        match refresh_stored(gateway, definition, old) {
            Ok(token) => return Ok(token),
            Err(error) => log_event(
                LogLevel::Warn,
                Some(&definition.name),
                &format!("could not refresh the token: {error}"),
            ),
        }
    }
    connect_server(gateway, definition, Some(&old.access_token))
}
