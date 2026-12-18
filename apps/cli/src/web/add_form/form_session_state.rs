use serde::{Deserialize, Serialize};

/// Where an add form opened for `codemode.addSite` stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FormSessionState {
    Open,
    /// The user saved the site with this name.
    Saved {
        site: String,
    },
    /// The user closed the form, or it stopped pinging.
    Closed,
}
