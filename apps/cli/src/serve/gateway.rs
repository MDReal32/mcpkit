use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use usemcpkit_manifest::ServerDefinition;

use super::local::RunningProgram;
use super::serve_error::ServeError;
use super::sites::served_sites;
use crate::log::{LogLevel, log_event};
use crate::web::WebApp;

/// What the MCP server works with: the web app that signs users in, the address it listens on, and the local programs
/// that serve self-hosted sites.
#[derive(Debug)]
pub struct Gateway {
    pub web: Arc<WebApp>,
    /// The address the web app listens on, such as `127.0.0.1:4780`.
    pub address: String,
    /// Whether this process serves the web app.
    pub serving: AtomicBool,
    /// Where usemcpkit's own uv and the local programs are installed.
    pub runtime: PathBuf,
    /// The local programs that are running, by server name (`jira/cybernet`).
    pub programs: Mutex<HashMap<String, RunningProgram>>,
}

impl Gateway {
    pub fn new(web: WebApp, address: String, runtime: PathBuf) -> Self {
        Self {
            web: Arc::new(web),
            address,
            serving: AtomicBool::new(false),
            runtime,
            programs: Mutex::default(),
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

    /// Every server a tool call may name, with its title: the definitions, then the self-hosted sites. When the sites
    /// cannot be read, they are left out and the reason is logged.
    pub fn servers(&self) -> Vec<(String, String)> {
        let mut servers: Vec<(String, String)> = self
            .web
            .definitions
            .iter()
            .map(|definition| (definition.name.clone(), definition.title.clone()))
            .collect();
        match served_sites(self) {
            Ok(sites) => servers.extend(
                sites
                    .into_iter()
                    .map(|site| (site.name, site.product.site_title.clone())),
            ),
            Err(error) => log_event(LogLevel::Warn, None, &format!("self-hosted sites left out: {error}")),
        }
        servers
    }

    /// The names of all servers, for messages.
    pub fn known_names(&self) -> String {
        self.servers()
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>()
            .join(", ")
    }
}
