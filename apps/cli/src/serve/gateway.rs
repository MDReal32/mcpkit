use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use usemcpkit_manifest::ServerDefinition;

use crate::web::WebApp;

use super::serve_error::ServeError;

/// What the MCP server works with: the web app that signs users in, and the address it listens on.
#[derive(Debug)]
pub struct Gateway {
    pub web: Arc<WebApp>,
    /// The address the web app listens on, such as `127.0.0.1:4780`.
    pub address: String,
    /// Whether this process serves the web app.
    pub serving: AtomicBool,
}

impl Gateway {
    pub fn new(web: WebApp, address: String) -> Self {
        Self {
            web: Arc::new(web),
            address,
            serving: AtomicBool::new(false),
        }
    }

    /// The definition of a server, by name.
    pub fn definition(&self, name: &str) -> Result<&ServerDefinition, ServeError> {
        self.web
            .definitions
            .iter()
            .find(|definition| definition.name == name)
            .ok_or_else(|| ServeError::UnknownServer {
                name: String::from(name),
                known: self.known_names(),
            })
    }

    /// The names of all servers, for messages.
    pub fn known_names(&self) -> String {
        self.web
            .definitions
            .iter()
            .map(|definition| definition.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}
