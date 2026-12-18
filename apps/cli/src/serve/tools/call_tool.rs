use std::rc::Rc;

use serde_json::Value;

use super::consts::{CODE_ARGUMENT, CODE_ARGUMENT_DESCRIPTION, EXECUTE_TOOL, SEARCH_TOOL};
use super::text_result::text_result;
use crate::log::{LogLevel, log_event};
use crate::serve::Gateway;
use crate::serve::code::{create_code_result, run_code};
use crate::serve::protocol::Progress;

/// Runs the code of a `search` or `execute` call. A failure becomes an error result the model can read, not a protocol
/// error.
pub fn call_tool(gateway: &Rc<Gateway>, name: &str, arguments: &Value, progress: Progress) -> Value {
    let allow_calls = match name {
        SEARCH_TOOL => false,
        EXECUTE_TOOL => true,
        other => {
            return text_result(
                &format!("no tool named \"{other}\"; the tools are {SEARCH_TOOL} and {EXECUTE_TOOL}"),
                true,
            );
        }
    };
    let Some(code) = arguments.get(CODE_ARGUMENT).and_then(Value::as_str) else {
        return text_result(
            &format!("\"{CODE_ARGUMENT}\" must be a string: {CODE_ARGUMENT_DESCRIPTION}"),
            true,
        );
    };
    let run = run_code(gateway, progress, allow_calls, code);
    match &run.result {
        Ok(_) => log_event(LogLevel::Info, None, &format!("{name} done")),
        Err(error) => log_event(LogLevel::Warn, None, &format!("{name} failed: {error}")),
    }
    create_code_result(run)
}
