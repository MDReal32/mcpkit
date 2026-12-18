use std::time::Instant;

use super::update_form_session::update_form_session;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Notes that an add form is still open.
pub fn ping_form_session(app: &WebApp, id: &str) -> Result<(), WebError> {
    update_form_session(app, id, |session| session.last_ping = Some(Instant::now()))?;
    log_event(LogLevel::Info, None, "the add form pinged");
    Ok(())
}
