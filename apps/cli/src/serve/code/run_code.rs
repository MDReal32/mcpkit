use std::rc::Rc;

use super::code_host::CodeHost;
use super::code_run::CodeRun;
use super::run_in_sandbox::run_in_sandbox;
use crate::serve::Gateway;
use crate::serve::protocol::Progress;

/// Runs the code of a `search` (no tool calls) or `execute` call.
pub fn run_code(gateway: &Rc<Gateway>, progress: Progress, allow_calls: bool, code: &str) -> CodeRun {
    let host = Rc::new(CodeHost::new(Rc::clone(gateway), progress, allow_calls));
    let result = run_in_sandbox(&host, code);
    CodeRun {
        result,
        logs: host.take_logs(),
        notes: host.take_notes(),
    }
}
