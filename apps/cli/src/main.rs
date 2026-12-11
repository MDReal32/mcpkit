mod bundled_definitions;
mod cli;
mod client_details;
mod consts;
mod credentials_path;
mod web;

use std::error::Error;
use std::time::Duration;

use clap::Parser;
use reqwest::blocking::Client;
use usemcpkit_auth::CredentialStore;

use crate::bundled_definitions::bundled_definitions;
use crate::cli::{Cli, Command};
use crate::client_details::client_details;
use crate::consts::{REQUEST_TIMEOUT_SECONDS, WEB_HOST};
use crate::credentials_path::credentials_path;
use crate::web::{WebApp, serve_web_app};

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    match Cli::parse().command {
        Command::Permissions { port } => {
            let address = format!("{WEB_HOST}:{port}");
            let http = Client::builder()
                .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
                .user_agent("usemcpkit")
                .build()?;
            let app = WebApp::new(
                bundled_definitions()?,
                CredentialStore::new(credentials_path()?),
                http,
                client_details(),
                format!("http://{address}"),
            );
            println!("Permissions: http://{address}");
            serve_web_app(&address, &app)
        }
    }
}
