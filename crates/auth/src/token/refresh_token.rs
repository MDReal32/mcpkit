use reqwest::blocking::Client;

use super::token_response::TokenResponse;
use crate::checked::checked;
use crate::{AuthError, StoredToken, TokenRefresh};

/// Trades a refresh token for a new access token. The old refresh token stays when the server issues no new one.
pub fn refresh_token(http: &Client, refresh: &TokenRefresh, now: u64) -> Result<StoredToken, AuthError> {
    let form = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh.refresh_token),
        ("client_id", refresh.client_id),
        ("resource", refresh.resource),
    ];
    let response = http.post(refresh.token_endpoint).form(&form).send()?;
    let token: TokenResponse = checked(response, refresh.token_endpoint)?.json()?;
    Ok(StoredToken {
        access_token: token.access_token,
        token_type: token.token_type,
        refresh_token: token
            .refresh_token
            .or_else(|| Some(String::from(refresh.refresh_token))),
        expires_at: token.expires_in.map(|seconds| now + seconds),
        scope: token.scope,
        client_id: Some(String::from(refresh.client_id)),
    })
}
