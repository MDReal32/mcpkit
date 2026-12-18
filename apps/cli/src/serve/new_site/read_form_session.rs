use crate::serve::{Gateway, ServeError};
use crate::web::FormSessionState;

/// Where the add form of a session stands, as the web app sees it.
pub fn read_form_session(gateway: &Gateway, id: &str) -> Result<FormSessionState, ServeError> {
    let endpoint = format!("{}/api/form-sessions/{id}", gateway.web.origin);
    gateway
        .web
        .http
        .get(&endpoint)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::json)
        .map_err(|error| ServeError::AddSite(format!("the page stopped answering about the add form: {error}")))
}
