use std::rc::Rc;
use std::time::Instant;

use rquickjs::{CatchResultExt, Context, Ctx, Function, Promise, Runtime};

use super::code_host::CodeHost;
use super::consts::{MAX_STACK_SIZE, MEMORY_LIMIT, PRELUDE, RUN_TIMEOUT};
use super::create_host_object::create_host_object;
use super::wrap_code::wrap_code;

/// Runs the code in a fresh QuickJS runtime of its own: the JSON of what it returned, `None` when that has no JSON, or
/// the error it threw. JavaScript that runs longer than the timeout, leaving out the time spent in calls to the host, is
/// interrupted.
pub fn run_in_sandbox(host: &Rc<CodeHost>, code: &str) -> Result<Option<String>, String> {
    let runtime = Runtime::new().map_err(|error| format!("cannot start the JavaScript runtime: {error}"))?;
    runtime.set_memory_limit(MEMORY_LIMIT);
    runtime.set_max_stack_size(MAX_STACK_SIZE);
    let started = Instant::now();
    let host_time = host.host_time();
    let over_time = move || started.elapsed().saturating_sub(host_time.get()) >= RUN_TIMEOUT;
    let interrupt = over_time.clone();
    runtime.set_interrupt_handler(Some(Box::new(interrupt)));
    let context = Context::full(&runtime).map_err(|error| format!("cannot start the JavaScript runtime: {error}"))?;
    let result = context.with(|ctx| evaluate(&ctx, host, &wrap_code(code)));
    match result {
        Err(_) if over_time() => Err(format!("the code ran longer than {} seconds", RUN_TIMEOUT.as_secs())),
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
