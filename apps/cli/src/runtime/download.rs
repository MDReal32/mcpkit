use std::time::Duration;

use reqwest::blocking::Client;

use super::consts::DOWNLOAD_TIMEOUT_SECONDS;
use super::runtime_error::RuntimeError;

/// The bytes at a url.
pub fn download(http: &Client, url: &str) -> Result<Vec<u8>, RuntimeError> {
    let response = http
        .get(url)
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECONDS))
        .send()?
        .error_for_status()?;
    Ok(response.bytes()?.to_vec())
}
