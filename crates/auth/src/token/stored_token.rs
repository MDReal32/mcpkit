use super::consts::EXPIRY_MARGIN_SECONDS;
use serde::{Deserialize, Serialize};

/// A token the user granted, as saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredToken {
    pub access_token: String,
    pub token_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// Seconds since the unix epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// The client the token was issued to, which must also refresh it. A later registration does not change it. Not
    /// set on tokens saved before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

impl StoredToken {
    /// Whether the access token is expired or about to be, so it must be renewed before it is used.
    pub fn needs_renewal(&self, now: u64) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= now + EXPIRY_MARGIN_SECONDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(expires_at: Option<u64>) -> StoredToken {
        StoredToken {
            access_token: String::from("a"),
            token_type: String::from("Bearer"),
            refresh_token: None,
            expires_at,
            scope: None,
            client_id: None,
        }
    }

    #[test]
    fn renews_a_token_that_is_about_to_expire() {
        assert!(token(Some(100)).needs_renewal(100));
        assert!(token(Some(129)).needs_renewal(100));
        assert!(!token(Some(131)).needs_renewal(100));
        assert!(!token(None).needs_renewal(100));
    }
}
