use reqwest::blocking::Client;

use super::device_authorization::DeviceAuthorization;
use super::device_code::DeviceCode;
use crate::AuthError;
use crate::checked::checked;

/// Asks the server for the code the user must enter (RFC 8628, section 3.1).
pub fn request_device_code(http: &Client, authorization: &DeviceAuthorization) -> Result<DeviceCode, AuthError> {
    let scope = authorization.scopes.join(" ");
    let mut form = vec![("client_id", authorization.client_id)];
    if !scope.is_empty() {
        form.push(("scope", scope.as_str()));
    }
    let response = http
        .post(authorization.endpoint)
        .header("Accept", "application/json")
        .form(&form)
        .send()?;
    Ok(checked(response, authorization.endpoint)?.json()?)
}
