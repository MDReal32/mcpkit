use usemcpkit_upstream::{McpSession, UpstreamError};

use super::reached::Reached;
use crate::serve::local::with_local;
use crate::serve::protocol::Progress;
use crate::serve::sites::find_site;
use crate::serve::upstream::with_upstream;
use crate::serve::{Gateway, ServeError};

/// Runs work against the server a tool call names: a self-hosted site through its local program, any other server
/// over its remote session.
pub fn with_server<T>(
    gateway: &Gateway,
    name: &str,
    progress: &Progress,
    work: impl Fn(&mut dyn McpSession) -> Result<T, UpstreamError>,
) -> Result<Reached<T>, ServeError> {
    if let Some(site) = find_site(gateway, name)? {
        return with_local(gateway, &site, progress, work);
    }
    let definition = gateway.definition(name)?;
    let value = with_upstream(gateway, definition, |client| work(client))?;
    Ok(Reached { value, note: None })
}
