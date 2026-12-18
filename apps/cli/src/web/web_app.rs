use std::collections::HashMap;
use std::sync::Mutex;

use reqwest::blocking::Client;
use usemcpkit_auth::{ClientDetails, CredentialStore};
use usemcpkit_manifest::ServerDefinition;

use crate::web::add_form::FormSession;
use crate::web::connection::{CALLBACK_PATH, PendingConnection};

/// Everything the permissions web app works with.
#[derive(Debug)]
pub struct WebApp {
    pub definitions: Vec<ServerDefinition>,
    pub store: CredentialStore,
    pub http: Client,
    /// What registered clients tell the consent screen about usemcpkit.
    pub client_details: Option<ClientDetails>,
    /// The address the app is reached at, such as `http://127.0.0.1:4780`.
    pub origin: String,
    pub pending: Mutex<HashMap<String, PendingConnection>>,
    /// The add forms opened for a waiting `codemode.addSite`, by id.
    pub form_sessions: Mutex<HashMap<String, FormSession>>,
}

impl WebApp {
    pub fn new(
        definitions: Vec<ServerDefinition>,
        store: CredentialStore,
        http: Client,
        client_details: Option<ClientDetails>,
        origin: String,
    ) -> Self {
        Self {
            definitions,
            store,
            http,
            client_details,
            origin,
            pending: Mutex::new(HashMap::new()),
            form_sessions: Mutex::new(HashMap::new()),
        }
    }

    /// The redirect uri registered for every server.
    pub fn redirect_uri(&self) -> String {
        format!("{}{}", self.origin, CALLBACK_PATH)
    }
}
