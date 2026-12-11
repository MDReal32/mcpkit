use serde::{Deserialize, Serialize};

/// A client registered with one authorization server, for one redirect uri.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredClient {
    pub client_id: String,
    pub redirect_uri: String,
}
