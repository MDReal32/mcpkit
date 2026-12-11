use serde::{Deserialize, Serialize};

use crate::ClientDetails;

/// A client registered with one authorization server, for one redirect uri, with the details it was registered with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredClient {
    pub client_id: String,
    pub redirect_uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<ClientDetails>,
}
