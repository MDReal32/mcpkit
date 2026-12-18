use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest::header::ACCEPT;
use serde_json::Value;
use usemcpkit_manifest::SelfHostedProduct;

use super::found_host::FoundHost;
use super::host_url::host_url;
use crate::web::WebError;

/// Asks a host for its version without a token. A host that answers it, or refuses it for want of a token, is the
/// product; anything else is not.
pub fn find_host(http: &Client, product: &SelfHostedProduct, host: &str) -> Result<FoundHost, WebError> {
    let failed = |reason: String| WebError::Host {
        host: String::from(host),
        reason,
    };
    let response = http
        .get(host_url(host, &product.version_path))
        .header(ACCEPT, "application/json")
        .send()
        .map_err(|error| failed(error.to_string()))?;
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        return Ok(FoundHost { version: None });
    }
    let not_product = || failed(format!("it does not answer like {}", product.title));
    if !status.is_success() {
        return Err(not_product());
    }
    let answer: Value = response.json().map_err(|_| not_product())?;
    let version = answer[&product.version_field].as_str().ok_or_else(not_product)?;
    Ok(FoundHost {
        version: Some(String::from(version)),
    })
}
