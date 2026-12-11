use serde_json::Value;

use crate::web::{LogLevel, log_event};

use super::consts::{EXECUTE_TOOL, SEARCH_TOOL};
use super::execute_tool::execute_tool;
use super::gateway::Gateway;
use super::search_tools::search_tools;
use super::serve_error::ServeError;
use super::text_result::text_result;

/// Runs a tool. A failure becomes an error result the model can read, not a protocol error.
pub fn call_tool(gateway: &Gateway, name: &str, arguments: &Value) -> Value {
    let outcome = match name {
        SEARCH_TOOL => search_tools(gateway, arguments),
        EXECUTE_TOOL => execute_tool(gateway, arguments),
        other => Err(ServeError::Connect(format!("no tool named \"{other}\""))),
    };
    let server = arguments.get("server").and_then(Value::as_str);
    match outcome {
        Ok(result) => {
            log_event(LogLevel::Info, server, &format!("{name} done"));
            result
        }
        Err(error) => {
            log_event(LogLevel::Warn, server, &format!("{name} failed: {error}"));
            text_result(&error.to_string(), true)
        }
    }
}
