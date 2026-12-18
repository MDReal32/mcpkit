use std::rc::Rc;
use std::time::Instant;

use rquickjs::{CatchResultExt, Context, Ctx, Function, Promise, Runtime};

use super::code_host::CodeHost;
use super::consts::{MAX_STACK_SIZE, MEMORY_LIMIT, PRELUDE, RUN_TIMEOUT};
use super::create_host_object::create_host_object;
use super::wrap_code::wrap_code;

/// Runs the code in a fresh QuickJS runtime of its own: the JSON of what it returned, `None` when that has no JSON, or
/// the error it threw. JavaScript still running at the deadline is interrupted; a tool call in progress then ends
/// first.
pub fn run_in_sandbox(host: &Rc<CodeHost>, code: &str) -> Result<Option<String>, String> {
    let runtime = Runtime::new().map_err(|error| format!("cannot start the JavaScript runtime: {error}"))?;
    runtime.set_memory_limit(MEMORY_LIMIT);
    runtime.set_max_stack_size(MAX_STACK_SIZE);
    let deadline = Instant::now() + RUN_TIMEOUT;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime).map_err(|error| format!("cannot start the JavaScript runtime: {error}"))?;
    let result = context.with(|ctx| evaluate(&ctx, host, &wrap_code(code)));
    match result {
        Err(_) if Instant::now() >= deadline => {
            Err(format!("the code ran longer than {} seconds", RUN_TIMEOUT.as_secs()))
        }
        other => other,
    }
}

/// Sets up `codemode` and `console`, runs the wrapped code and waits for it.
fn evaluate(ctx: &Ctx<'_>, host: &Rc<CodeHost>, script: &str) -> Result<Option<String>, String> {
    let object = create_host_object(ctx, host)
        .catch(ctx)
        .map_err(|error| error.to_string())?;
    let prelude: Function = ctx.eval(PRELUDE).catch(ctx).map_err(|error| error.to_string())?;
    prelude
        .call::<_, ()>((object,))
        .catch(ctx)
        .map_err(|error| error.to_string())?;
    let promise: Promise = ctx.eval(script).catch(ctx).map_err(|error| error.to_string())?;
    promise
        .finish::<Option<String>>()
        .catch(ctx)
        .map_err(|error| error.to_string())
}
