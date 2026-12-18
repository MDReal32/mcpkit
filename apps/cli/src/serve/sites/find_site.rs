use crate::serve::{Gateway, ServeError};

use super::served_sites::served_sites;
use super::site_target::SiteTarget;

/// The site a server name names, or `None` when the name is not of a site (`jira/cybernet`).
pub fn find_site<'a>(gateway: &'a Gateway, name: &str) -> Result<Option<SiteTarget<'a>>, ServeError> {
    if !name.contains('/') {
        return Ok(None);
    }
    Ok(served_sites(gateway)?.into_iter().find(|site| site.name == name))
}
