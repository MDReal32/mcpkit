use reqwest::blocking::Client;
use reqwest::header::ACCEPT;
use serde_json::Value;

/// GETs a url, with the token when one is given, and reads its JSON answer. The error says why, for the user.
pub fn get_json(http: &Client, url: &str, token: Option<&str>) -> Result<Value, String> {
    let mut request = http.get(url).header(ACCEPT, "application/json");
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request.send().map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("{url} answered {}", status.as_u16()));
    }
    response.json().map_err(|error| error.to_string())
}
