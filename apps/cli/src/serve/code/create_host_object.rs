use std::rc::Rc;

use rquickjs::{Ctx, Function, Object};

use super::code_host::CodeHost;
use super::create_envelope::create_envelope;

/// The object the prelude receives: the host's functions, each answering with an envelope.
pub fn create_host_object<'js>(ctx: &Ctx<'js>, host: &Rc<CodeHost>) -> rquickjs::Result<Object<'js>> {
    let object = Object::new(ctx.clone())?;
    let servers_host = Rc::clone(host);
    object.set(
        "servers",
        Function::new(ctx.clone(), move || create_envelope(Ok(servers_host.servers())))?,
    )?;
    let tools_host = Rc::clone(host);
    object.set(
        "tools",
        Function::new(ctx.clone(), move |server: Option<String>| {
            create_envelope(tools_host.tools(server.as_deref()))
        })?,
    )?;
    let call_host = Rc::clone(host);
    object.set(
        "call",
        Function::new(ctx.clone(), move |id: String, args: String| {
            create_envelope(call_host.call(&id, &args))
        })?,
    )?;
    let add_site_host = Rc::clone(host);
    object.set(
        "addSite",
        Function::new(ctx.clone(), move |server: String, site: String| {
            create_envelope(add_site_host.add_site(&server, &site))
        })?,
    )?;
    let log_host = Rc::clone(host);
    object.set(
        "log",
        Function::new(ctx.clone(), move |line: String| log_host.log(line))?,
    )?;
    Ok(object)
}
