use usemcpkit_auth::StoredHost;
use usemcpkit_manifest::{SelfHostedProduct, ServerDefinition};

/// A self-hosted site whose tools come from the local program, as one server of `search` and `execute`.
#[derive(Debug, Clone)]
pub struct SiteTarget<'a> {
    /// The server name: the product, then the site (`jira/cybernet`).
    pub name: String,
    pub definition: &'a ServerDefinition,
    pub product: &'a SelfHostedProduct,
    pub host: StoredHost,
}
