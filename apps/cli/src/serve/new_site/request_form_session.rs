use serde_json::Value;

use crate::serve::{Gateway, ServeError};

/// Asks the web app for the session of an add form about to be opened, and returns its id.
pub fn request_form_session(gateway: &Gateway) -> Result<String, ServeError> {
    let endpoint = format!("{}/api/form-sessions", gateway.web.origin);
    let unreachable = |error: reqwest::Error| {
        ServeError::AddSite(format!("the page at {} is not reachable: {error}", gateway.web.origin))
    };
    let answer: Value = gateway
        .web
        .http
        .post(&endpoint)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::json)
        .map_err(unreachable)?;
    answer
        .get("id")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ServeError::AddSite(String::from("the page gave no form session")))
}
