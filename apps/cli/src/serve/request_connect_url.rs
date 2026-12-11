use serde_json::Value;

use super::gateway::Gateway;
use super::serve_error::ServeError;

/// Asks the web app to start the sign-in of a server and returns the url the user must open.
pub fn request_connect_url(gateway: &Gateway, name: &str) -> Result<String, ServeError> {
    let endpoint = format!("{}/api/servers/{name}/connect", gateway.web.origin);
    let response = gateway.web.http.post(&endpoint).send().map_err(|error| {
        ServeError::Connect(format!(
            "the sign-in page at {} is not reachable: {error}",
            gateway.web.origin
        ))
    })?;
    let status = response.status();
    let body = response
        .text()
        .map_err(|error| ServeError::Connect(format!("the sign-in page gave no answer: {error}")))?;
    if !status.is_success() {
        return Err(ServeError::Connect(format!(
            "the sign-in could not start ({status}): {body}"
        )));
    }
    let answer: Value = serde_json::from_str(&body)
        .map_err(|error| ServeError::Connect(format!("the sign-in page gave an answer that is not JSON: {error}")))?;
    answer
        .get("url")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ServeError::Connect(String::from("the sign-in page gave no url")))
}
