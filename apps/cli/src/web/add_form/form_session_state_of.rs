use std::time::Instant;

use super::form_session_state::FormSessionState;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Where a form session stands. A session that ended is forgotten once its end was read.
pub fn form_session_state_of(app: &WebApp, id: &str) -> Result<FormSessionState, WebError> {
    let mut sessions = app.form_sessions.lock().expect("the form sessions lock is poisoned");
    let state = sessions
        .get(id)
        .ok_or(WebError::UnknownFormSession)?
        .state(Instant::now());
    if state != FormSessionState::Open {
        log_event(LogLevel::Info, None, &format!("the add form ended: {state:?}"));
        sessions.remove(id);
    }
    Ok(state)
}
