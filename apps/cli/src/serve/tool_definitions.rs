use serde_json::{Value, json};

use super::consts::{EXECUTE_TOOL, SEARCH_TOOL};
use super::gateway::Gateway;

/// The `tools/list` result: the two tools, with the server names the model may use.
pub fn tool_definitions(gateway: &Gateway) -> Value {
    let servers = gateway
        .web
        .definitions
        .iter()
        .map(|definition| format!("{} ({})", definition.name, definition.title))
        .collect::<Vec<_>>()
        .join(", ");
    let server = json!({ "type": "string", "description": format!("The server. One of: {servers}.") });
    json!({
        "tools": [
            {
                "name": SEARCH_TOOL,
                "description": "List the tools of a server, optionally only those whose name or description holds the query. When the server is not connected, the sign-in opens in the browser first.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "server": server,
                        "query": { "type": "string", "description": "Text the name or description of a tool must hold." }
                    },
                    "required": ["server"]
                }
            },
            {
                "name": EXECUTE_TOOL,
                "description": "Call a tool of a server. When the server is not connected, the sign-in opens in the browser first.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "server": server,
                        "tool": { "type": "string", "description": "The name of the tool, as search lists it." },
                        "arguments": { "type": "object", "description": "The arguments of the tool." }
                    },
                    "required": ["server", "tool"]
                }
            }
        ]
    })
}
