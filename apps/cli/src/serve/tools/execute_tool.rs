use serde_json::{Value, json};

use super::server_argument::server_argument;
use super::with_note::with_note;
use crate::serve::protocol::Progress;
use crate::serve::reach::with_server;
use crate::serve::{Gateway, ServeError};

/// The `execute` tool: calls one tool of one server and returns its result as the server sent it.
pub fn execute_tool(gateway: &Gateway, arguments: &Value, progress: &Progress) -> Result<Value, ServeError> {
    let server = server_argument(arguments)?;
    let tool = arguments
        .get("tool")
        .and_then(Value::as_str)
        .ok_or(ServeError::Argument("tool"))?;
    let tool_arguments = match arguments.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(object @ Value::Object(_)) => object.clone(),
        Some(_) => return Err(ServeError::Argument("arguments")),
    };
    let reached = with_server(gateway, server, progress, |client| {
        client.call_tool(tool, tool_arguments.clone())
    })?;
    Ok(with_note(reached.value, reached.note))
}
