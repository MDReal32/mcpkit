use reqwest::blocking::Response;

use crate::AuthError;

/// Turns a non-success status into an error that names the url.
pub fn checked(response: Response, url: &str) -> Result<Response, AuthError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    Err(AuthError::Status {
        url: String::from(url),
        status: status.as_u16(),
    })
}
