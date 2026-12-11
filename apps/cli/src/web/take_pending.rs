use super::finish_connection::CallbackQuery;
use super::pending_connection::PendingConnection;
use super::web_app::WebApp;
use super::web_error::WebError;

/// Takes the sign-in a state belongs to. A state works once: it is removed here.
pub fn take_pending(app: &WebApp, query: &CallbackQuery) -> Result<PendingConnection, WebError> {
    let state = query.state.as_deref().ok_or(WebError::MissingParameter("state"))?;
    app.pending
        .lock()
        .expect("the pending sign-ins lock is poisoned")
        .remove(state)
        .ok_or(WebError::UnknownState)
}
