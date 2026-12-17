use reqwest::blocking::Client;
use usemcpkit_manifest::SelfHostedProduct;

use super::get_json::get_json;
use super::host_url::host_url;
use crate::web::WebError;

/// Asks a host for its version, and checks that it accepts the token. Returns the version.
pub fn probe_host(http: &Client, product: &SelfHostedProduct, host: &str, token: &str) -> Result<String, WebError> {
    let failed = |reason: String| WebError::Host {
        host: String::from(host),
        reason,
    };
    let answer = get_json(http, &host_url(host, &product.version_path), None).map_err(failed)?;
    let version = answer[&product.version_field]
        .as_str()
        .ok_or_else(|| failed(format!("its answer has no {}", product.version_field)))?;
    let user = get_json(http, &host_url(host, &product.user_path), Some(token))
        .map_err(|_| WebError::TokenRefused(String::from(host)))?;
    if user.get(&product.user_field).is_none() {
        return Err(WebError::TokenRefused(String::from(host)));
    }
    Ok(String::from(version))
}
