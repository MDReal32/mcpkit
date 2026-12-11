use std::path::PathBuf;

use reqwest::blocking::Client;
use usemcpkit_auth::{ClientDetails, CredentialStore};
use usemcpkit_manifest::parse_definition;

use super::web_app::WebApp;

/// A web app over the bundled Cloudflare definition and an empty credentials file in its own temporary folder.
pub fn test_app(label: &str) -> (WebApp, PathBuf) {
    let folder = std::env::temp_dir().join(format!("usemcpkit-web-{label}-{}", std::process::id()));
    let definition = parse_definition(include_str!("../../../servers/build/cloudflare.toml")).expect("definition");
    let app = WebApp::new(
        vec![definition],
        CredentialStore::new(folder.join("credentials.toml")),
        Client::new(),
        ClientDetails::default(),
        String::from("http://127.0.0.1:4780"),
    );
    (app, folder)
}
