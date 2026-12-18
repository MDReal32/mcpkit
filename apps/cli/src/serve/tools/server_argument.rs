use serde_json::Value;

use crate::serve::ServeError;

/// The server a tool call names in its `server` argument.
pub fn server_argument(arguments: &Value) -> Result<&str, ServeError> {
    arguments
        .get("server")
        .and_then(Value::as_str)
        .ok_or(ServeError::Argument("server"))
}
