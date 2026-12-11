use reqwest::blocking::Client;
use serde::de::DeserializeOwned;

use crate::AuthError;
use crate::checked::checked;

/// GETs a url and reads its JSON body.
pub fn fetch_json<T: DeserializeOwned>(http: &Client, url: &str) -> Result<T, AuthError> {
    let response = http.get(url).header("Accept", "application/json").send()?;
    Ok(checked(response, url)?.json()?)
}
