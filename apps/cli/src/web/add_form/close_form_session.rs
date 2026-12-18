use super::update_form_session::update_form_session;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Notes that the user left an add form.
pub fn close_form_session(app: &WebApp, id: &str) -> Result<(), WebError> {
    update_form_session(app, id, |session| session.closed = true)?;
    log_event(LogLevel::Info, None, "the add form was closed in the page");
    Ok(())
}
