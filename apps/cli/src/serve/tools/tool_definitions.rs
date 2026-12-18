use serde_json::{Value, json};

use super::consts::{
    CODE_ARGUMENT, CODE_ARGUMENT_DESCRIPTION, EXECUTE_API, EXECUTE_EXAMPLE, EXECUTE_INTRO, EXECUTE_TOOL, SANDBOX_NOTE,
    SEARCH_API, SEARCH_EXAMPLE, SEARCH_INTRO, SEARCH_TOOL, SERVERS_HEADING,
};
use crate::serve::Gateway;

/// The `tools/list` result: `search`, which only reads, and `execute`, which may change things. The search tool's
/// description ends with the servers, so the model knows the ids to start from.
pub fn tool_definitions(gateway: &Gateway) -> Value {
    let servers = gateway
        .servers()
        .into_iter()
        .map(|(name, title)| format!("- {name}: {title}"))
        .collect::<Vec<_>>()
        .join("\n");
    let input_schema = json!({
        "type": "object",
        "properties": { CODE_ARGUMENT: { "type": "string", "description": CODE_ARGUMENT_DESCRIPTION } },
        "required": [CODE_ARGUMENT],
    });
    json!({
        "tools": [
            {
                "name": SEARCH_TOOL,
                "description": format!("{SEARCH_INTRO} {SANDBOX_NOTE}\n\n{SEARCH_API}\n\n{SEARCH_EXAMPLE}\n\n{SERVERS_HEADING}\n{servers}"),
                "inputSchema": input_schema,
                "annotations": { "readOnlyHint": true },
            },
            {
                "name": EXECUTE_TOOL,
                "description": format!("{EXECUTE_INTRO} {SANDBOX_NOTE}\n\n{EXECUTE_API}\n\n{EXECUTE_EXAMPLE}"),
                "inputSchema": input_schema,
                "annotations": { "readOnlyHint": false },
            }
        ]
    })
}
