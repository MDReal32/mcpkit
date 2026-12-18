use std::time::{Duration, Instant};

use super::consts::{MISSED_PINGS, PING_SECONDS};
use super::form_session_state::FormSessionState;

/// An add form opened for a waiting `codemode.addSite`: alive while it pings, done when its site is saved.
#[derive(Debug)]
pub struct FormSession {
    pub opened: Instant,
    pub last_ping: Option<Instant>,
    pub closed: bool,
    pub saved: Option<String>,
}

impl FormSession {
    pub fn new(now: Instant) -> Self {
        Self {
            opened: now,
            last_ping: None,
            closed: false,
            saved: None,
        }
    }

    /// A saved site wins over a close; a form that missed [`MISSED_PINGS`] pings in a row, counted from when it was
    /// opened until its first ping, is closed.
    pub fn state(&self, now: Instant) -> FormSessionState {
        if let Some(site) = &self.saved {
            return FormSessionState::Saved { site: site.clone() };
        }
        let silent = now.duration_since(self.last_ping.unwrap_or(self.opened));
        if self.closed || silent > Duration::from_secs(PING_SECONDS * MISSED_PINGS) {
            return FormSessionState::Closed;
        }
        FormSessionState::Open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_open_while_it_pings_and_closed_after_three_missed_pings() {
        let opened = Instant::now();
        let mut session = FormSession::new(opened);
        let minute = Duration::from_secs(PING_SECONDS);
        assert_eq!(session.state(opened + minute * 2), FormSessionState::Open);
        assert_eq!(
            session.state(opened + minute * 3 + Duration::from_secs(1)),
            FormSessionState::Closed
        );
        session.last_ping = Some(opened + minute * 3);
        assert_eq!(session.state(opened + minute * 5), FormSessionState::Open);
        session.closed = true;
        assert_eq!(session.state(opened + minute * 5), FormSessionState::Closed);
        session.saved = Some(String::from("company"));
        assert_eq!(
            session.state(opened + minute * 5),
            FormSessionState::Saved {
                site: String::from("company")
            }
        );
    }
}
