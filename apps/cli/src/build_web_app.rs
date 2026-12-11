use std::error::Error;
use std::time::Duration;

use reqwest::blocking::Client;
use usemcpkit_auth::CredentialStore;

use crate::bundled_definitions::bundled_definitions;
use crate::client_details::client_details;
use crate::consts::REQUEST_TIMEOUT_SECONDS;
use crate::credentials_path::credentials_path;
use crate::web::WebApp;

/// The web app for an address: every bundled server, the credentials file and one HTTP client.
pub fn build_web_app(address: &str) -> Result<WebApp, Box<dyn Error + Send + Sync>> {
    let http = Client::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
        .user_agent("usemcpkit")
        .build()?;
    Ok(WebApp::new(
        bundled_definitions()?,
        CredentialStore::new(credentials_path()?),
        http,
        client_details(),
        format!("http://{address}"),
    ))
}
