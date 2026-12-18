use super::form_session::FormSession;
use crate::web::{WebApp, WebError};

/// Changes one form session; an id that is not open is an error.
pub fn update_form_session(app: &WebApp, id: &str, change: impl FnOnce(&mut FormSession)) -> Result<(), WebError> {
    let mut sessions = app.form_sessions.lock().expect("the form sessions lock is poisoned");
    let session = sessions.get_mut(id).ok_or(WebError::UnknownFormSession)?;
    change(session);
    Ok(())
}
