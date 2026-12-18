use crate::StoredToken;

/// Where a server stands for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    NotConnected,
    Connected,
    Expired,
}

impl ConnectionState {
    /// The state of a saved token at a given time. A token that can be refreshed does not expire for the user.
    pub fn of(token: Option<&StoredToken>, now: u64) -> Self {
        let Some(token) = token else {
            return Self::NotConnected;
        };
        match token.expires_at {
            Some(expires_at) if expires_at <= now && token.refresh_token.is_none() => Self::Expired,
            _ => Self::Connected,
        }
    }

    /// The text shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::NotConnected => "not connected",
            Self::Connected => "connected",
            Self::Expired => "expired",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(expires_at: Option<u64>, refresh_token: Option<&str>) -> StoredToken {
        StoredToken {
            access_token: String::from("a"),
            token_type: String::from("Bearer"),
            refresh_token: refresh_token.map(String::from),
            expires_at,
            scope: None,
            client_id: None,
        }
    }

    #[test]
    fn no_token_is_not_connected() {
        assert_eq!(ConnectionState::of(None, 100), ConnectionState::NotConnected);
    }

    #[test]
    fn a_valid_token_is_connected() {
        assert_eq!(
            ConnectionState::of(Some(&token(Some(200), None)), 100),
            ConnectionState::Connected
        );
        assert_eq!(
            ConnectionState::of(Some(&token(None, None)), 100),
            ConnectionState::Connected
        );
    }

    #[test]
    fn an_old_token_is_expired_unless_it_can_be_refreshed() {
        assert_eq!(
            ConnectionState::of(Some(&token(Some(100), None)), 100),
            ConnectionState::Expired
        );
        assert_eq!(
            ConnectionState::of(Some(&token(Some(100), Some("r"))), 100),
            ConnectionState::Connected
        );
    }
}
