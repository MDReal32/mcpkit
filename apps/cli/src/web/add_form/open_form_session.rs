use std::time::Instant;

use usemcpkit_auth::random_token;

use super::form_session::FormSession;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Starts the session of an add form about to be opened, and returns its id.
pub fn open_form_session(app: &WebApp) -> Result<String, WebError> {
    let id = random_token()?;
    app.form_sessions
        .lock()
        .expect("the form sessions lock is poisoned")
        .insert(id.clone(), FormSession::new(Instant::now()));
    log_event(LogLevel::Info, None, "an add form is opened for a waiting call");
    Ok(id)
}
