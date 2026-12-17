use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::self_hosted_site::SelfHostedSite;
use crate::{StoredClient, StoredToken};

/// The content of the credentials file: clients by issuer, tokens by server name, and the self-hosted sites of a server
/// by their name.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CredentialFile {
    #[serde(default)]
    pub clients: BTreeMap<String, StoredClient>,
    #[serde(default)]
    pub servers: BTreeMap<String, StoredToken>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub self_hosted: BTreeMap<String, BTreeMap<String, SelfHostedSite>>,
}
