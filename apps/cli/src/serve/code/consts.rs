use std::time::Duration;

/// How long one run may take; JavaScript still running then is interrupted.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(120);

pub const MEMORY_LIMIT: usize = 64 * 1024 * 1024;

pub const MAX_STACK_SIZE: usize = 1024 * 1024;

/// About 6000 tokens; longer output is cut so one run cannot flood the model's context.
pub const MAX_OUTPUT_CHARS: usize = 24_000;

/// The key of the returned value in `structuredContent`, which MCP requires to be an object.
pub const STRUCTURED_RESULT_KEY: &str = "result";

pub const TRUNCATED_MARKER: &str = "--- TRUNCATED ---";

pub const CONSOLE_HEADING: &str = "--- console ---";

/// Between the server and the tool name in a tool id (`github:get_me`). Server names never hold it.
pub const TOOL_ID_SEPARATOR: char = ':';

pub const FAILED_TOOL_TEXT: &str = "the tool failed without saying why";

pub const CALLS_NOT_ALLOWED: &str = "codemode.call is only available in the execute tool";

pub const ADD_SITE_NOT_ALLOWED: &str = "codemode.addSite is only available in the execute tool";

/// Called with the host object; defines `codemode` and `console` and keeps the host out of the globals.
pub const PRELUDE: &str = include_str!("prelude.js");

/// The model's function goes where [`CODE_PLACEHOLDER`] is; the promise it evaluates to resolves to the JSON of what
/// the function returned, or to `null` when that has no JSON.
pub const WRAPPER: &str = include_str!("wrapper.js");

pub const CODE_PLACEHOLDER: &str = "__USEMCPKIT_CODE__";
