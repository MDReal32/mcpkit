use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{StoredClient, StoredToken};

/// The content of the credentials file: clients by issuer and tokens by server name.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CredentialFile {
    #[serde(default)]
    pub clients: BTreeMap<String, StoredClient>,
    #[serde(default)]
    pub servers: BTreeMap<String, StoredToken>,
}
