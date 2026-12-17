use serde::{Deserialize, Serialize};

/// A self-hosted product the user added: its host, the personal access token it accepted and the version it reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredHost {
    /// The host, with a context path when it has one (`jira.cybernet.az`, `example.org/jira`).
    pub host: String,
    pub token: String,
    pub version: String,
}
