use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use usemcpkit_upstream::{McpSession, UpstreamError};

use super::consts::{ADD_SITE_NOT_ALLOWED, CALLS_NOT_ALLOWED, MAX_OUTPUT_CHARS, TOOL_ID_SEPARATOR};
use super::find_tools_scope::find_tools_scope;
use super::read_mcp_result::read_mcp_result;
use super::split_tool_id::split_tool_id;
use crate::serve::Gateway;
use crate::serve::new_site::{AddSiteRequest, add_site};
use crate::serve::protocol::Progress;
use crate::serve::reach::with_server;
use crate::serve::sites::served_sites;

/// What the sandboxed code reaches through `codemode` and `console`; one host serves one run.
pub struct CodeHost {
    gateway: Rc<Gateway>,
    progress: Progress,
    allow_calls: bool,
    logs: RefCell<Vec<String>>,
    logged_chars: Cell<usize>,
    notes: RefCell<Vec<String>>,
    host_time: Rc<Cell<Duration>>,
}

impl CodeHost {
    /// `allow_calls` is false for the search tool, whose code may only look tools up.
    pub fn new(gateway: Rc<Gateway>, progress: Progress, allow_calls: bool) -> Self {
        Self {
            gateway,
            progress,
            allow_calls,
            logs: RefCell::default(),
            logged_chars: Cell::new(0),
            notes: RefCell::default(),
            host_time: Rc::default(),
        }
    }

    /// The time the run spent in calls to the host so far: tool calls, sign-ins and the user saving a site. The run
    /// timeout counts only the rest.
    pub fn host_time(&self) -> Rc<Cell<Duration>> {
        Rc::clone(&self.host_time)
    }

    /// Every server the code may name, with its title as its description, and the products a self-hosted site can be
    /// added for.
    pub fn servers(&self) -> Value {
        let servers: Vec<Value> = self
            .gateway
            .servers()
            .into_iter()
            .map(|(id, title)| {
                let mut server = json!({ "id": id, "description": title });
                let products = self
                    .gateway
                    .web
                    .definitions
                    .iter()
                    .find(|definition| definition.name == id)
                    .and_then(|definition| definition.self_hosted.as_ref());
                if let Some(products) = products {
                    let products: Vec<Value> = products
                        .iter()
                        .map(|product| json!({ "name": product.name, "title": product.site_title }))
                        .collect();
                    server["products"] = Value::Array(products);
                }
                server
            })
            .collect();
        Value::Array(servers)
    }

    /// Opens the page's add form for a self-hosted site, prefilled, and waits until the user saves it there; `site` is
    /// the JSON of what the code passed.
    pub fn add_site(&self, server: &str, site: &str) -> Result<Value, String> {
        if !self.allow_calls {
            return Err(String::from(ADD_SITE_NOT_ALLOWED));
        }
        let request: AddSiteRequest = serde_json::from_str(site)
            .map_err(|error| format!("the site must be {{ host, name?, product? }}: {error}"))?;
        let id = self
            .timed(|| add_site(&self.gateway, server, &request))
            .map_err(|error| error.to_string())?;
        let served = served_sites(&self.gateway)
            .map_err(|error| error.to_string())?
            .iter()
            .any(|site| site.name == id);
        Ok(json!({ "id": id, "served": served }))
    }

    /// The tools of one server, or those whose ids start with the query when it is the start of a tool id.
    pub fn tools(&self, query: Option<&str>) -> Result<Value, String> {
        let names: Vec<String> = self.gateway.servers().into_iter().map(|(name, _)| name).collect();
        let query = query.ok_or_else(|| format!("codemode.tools needs a server; servers: {}", names.join(", ")))?;
        let scope = find_tools_scope(&names, query)?;
        let tools = self.reach(&scope.server, |client| client.list_tools())?;
        let listed: Vec<Value> = tools
            .into_iter()
            .filter_map(|tool| {
                let name = tool.get("name")?.as_str()?;
                if scope.prefix.as_deref().is_some_and(|prefix| !name.starts_with(prefix)) {
                    return None;
                }
                Some(json!({
                    "id": format!("{}{TOOL_ID_SEPARATOR}{name}", scope.server),
                    "description": tool.get("description").cloned().unwrap_or_else(|| json!("")),
                    "inputSchema": tool.get("inputSchema").cloned().unwrap_or_else(|| json!({})),
                }))
            })
            .collect();
        Ok(Value::Array(listed))
    }

    /// Runs a tool; `args` is the JSON of the arguments object the code passed.
    pub fn call(&self, id: &str, args: &str) -> Result<Value, String> {
        if !self.allow_calls {
            return Err(String::from(CALLS_NOT_ALLOWED));
        }
        let (server, tool) = split_tool_id(id)?;
        let arguments: Map<String, Value> =
            serde_json::from_str(args).map_err(|error| format!("the arguments of {id} must be an object: {error}"))?;
        let result = self.reach(server, |client| {
            client.call_tool(tool, Value::Object(arguments.clone()))
        })?;
        read_mcp_result(&result)
    }

    /// Keeps a console line until the logs alone fill the output; later lines would be cut anyway.
    pub fn log(&self, line: String) {
        let logged = self.logged_chars.get();
        if logged >= MAX_OUTPUT_CHARS {
            return;
        }
        self.logged_chars.set(logged + line.chars().count());
        self.logs.borrow_mut().push(line);
    }

    pub fn take_logs(&self) -> Vec<String> {
        self.logs.take()
    }

    /// The notes to the user from this run, such as a first-use install.
    pub fn take_notes(&self) -> Vec<String> {
        self.notes.take()
    }

    fn reach<T>(
        &self,
        server: &str,
        work: impl Fn(&mut dyn McpSession) -> Result<T, UpstreamError>,
    ) -> Result<T, String> {
        let reached = self
            .timed(|| with_server(&self.gateway, server, &self.progress, work))
            .map_err(|error| error.to_string())?;
        if let Some(note) = reached.note {
            self.notes.borrow_mut().push(note);
        }
        Ok(reached.value)
    }

    fn timed<T>(&self, call: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let value = call();
        self.host_time.set(self.host_time.get() + started.elapsed());
        value
    }
}
