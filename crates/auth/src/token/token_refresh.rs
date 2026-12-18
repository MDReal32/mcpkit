/// Everything needed to trade a refresh token for a new access token.
#[derive(Debug, Clone, Copy)]
pub struct TokenRefresh<'a> {
    pub token_endpoint: &'a str,
    pub client_id: &'a str,
    pub refresh_token: &'a str,
    pub resource: &'a str,
}
