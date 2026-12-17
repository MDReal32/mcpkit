use serde_json::Value;
use usemcpkit_manifest::ServerDefinition;

use crate::serve::{Gateway, ServeError};

/// The server a tool call names in its `server` argument.
pub fn server_argument<'a>(gateway: &'a Gateway, arguments: &Value) -> Result<&'a ServerDefinition, ServeError> {
    let name = arguments
        .get("server")
        .and_then(Value::as_str)
        .ok_or(ServeError::Argument("server"))?;
    gateway.definition(name)
}
