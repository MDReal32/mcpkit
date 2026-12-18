use usemcpkit_auth::StoredHost;
use usemcpkit_manifest::{SelfHostedProduct, ServerDefinition};

use super::site_tools::SiteTools;

/// A self-hosted site whose tools are served, as one server of `search` and `execute`.
#[derive(Debug, Clone)]
pub struct SiteTarget<'a> {
    /// The server name: the product, then the site (`jira/cybernet`).
    pub name: String,
    pub definition: &'a ServerDefinition,
    pub product: &'a SelfHostedProduct,
    pub host: StoredHost,
    pub tools: SiteTools<'a>,
}
