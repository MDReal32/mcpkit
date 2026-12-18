use reqwest::blocking::Client;

use super::token_response::TokenResponse;
use crate::checked::checked;
use crate::{AuthError, CodeExchange, StoredToken};

/// Trades the code from the redirect for a token (authorization code grant with PKCE).
pub fn exchange_code(http: &Client, exchange: &CodeExchange, now: u64) -> Result<StoredToken, AuthError> {
    let form = [
        ("grant_type", "authorization_code"),
        ("code", exchange.code),
        ("redirect_uri", exchange.redirect_uri),
        ("client_id", exchange.client_id),
        ("code_verifier", exchange.verifier),
        ("resource", exchange.resource),
    ];
    let response = http.post(exchange.token_endpoint).form(&form).send()?;
    let token: TokenResponse = checked(response, exchange.token_endpoint)?.json()?;
    Ok(StoredToken {
        access_token: token.access_token,
        token_type: token.token_type,
        refresh_token: token.refresh_token,
        expires_at: token.expires_in.map(|seconds| now + seconds),
        scope: token.scope,
        client_id: Some(String::from(exchange.client_id)),
    })
}
