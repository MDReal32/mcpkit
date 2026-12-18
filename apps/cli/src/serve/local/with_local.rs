use std::collections::hash_map::Entry;
use std::sync::PoisonError;

use usemcpkit_upstream::{McpSession, UpstreamError};

use super::start_program::start_program;
use crate::serve::protocol::Progress;
use crate::serve::reach::Reached;
use usemcpkit_manifest::LocalProgram;

use crate::serve::sites::SiteTarget;
use crate::serve::{Gateway, ServeError};

/// Runs work against the local program of a site. The program keeps running for the next call; it is started again
/// when the site's host or token changed, and once more when it stopped.
pub fn with_local<T>(
    gateway: &Gateway,
    site: &SiteTarget,
    program: &LocalProgram,
    progress: &Progress,
    work: impl Fn(&mut dyn McpSession) -> Result<T, UpstreamError>,
) -> Result<Reached<T>, ServeError> {
    let mut programs = gateway.programs.lock().unwrap_or_else(PoisonError::into_inner);
    if programs
        .get(&site.name)
        .is_some_and(|running| running.host != site.host)
    {
        programs.remove(&site.name);
    }
    let mut note = None;
    let running = match programs.entry(site.name.clone()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            let (running, installed) = start_program(gateway, site, program, progress)?;
            note = installed;
            entry.insert(running)
        }
    };
    match work(&mut running.client) {
        Ok(value) => Ok(Reached { value, note }),
        Err(UpstreamError::Closed) => {
            let (mut running, _) = start_program(gateway, site, program, progress)?;
            let value = work(&mut running.client);
            programs.insert(site.name.clone(), running);
            Ok(Reached { value: value?, note })
        }
        Err(error) => {
            programs.remove(&site.name);
            Err(error.into())
        }
    }
}
