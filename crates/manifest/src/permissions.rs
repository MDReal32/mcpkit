use serde::{Deserialize, Serialize};

/// Where the user manages what a server may do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Permissions {
    /// The settings page of the service, opened in the browser.
    Url { url: String },
}
