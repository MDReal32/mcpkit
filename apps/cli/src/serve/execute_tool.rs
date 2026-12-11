use serde_json::{Value, json};

use super::gateway::Gateway;
use super::serve_error::ServeError;
use super::server_argument::server_argument;
use super::with_upstream::with_upstream;

/// The `execute` tool: calls one tool of one server and returns its result as the server sent it.
pub fn execute_tool(gateway: &Gateway, arguments: &Value) -> Result<Value, ServeError> {
    let definition = server_argument(gateway, arguments)?;
    let tool = arguments
        .get("tool")
        .and_then(Value::as_str)
        .ok_or(ServeError::Argument("tool"))?;
    let tool_arguments = match arguments.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(object @ Value::Object(_)) => object.clone(),
        Some(_) => return Err(ServeError::Argument("arguments")),
    };
    with_upstream(gateway, definition, |client| {
        client.call_tool(tool, tool_arguments.clone())
    })
}
