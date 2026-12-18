use serde::{Deserialize, Serialize};

/// A page on a self-hosted host where the user creates a personal access token, linked from the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(object))]
pub struct TokenPage {
    /// The text of the link.
    pub title: String,
    /// The path on the host, with a query that prefills the form when the host reads one.
    pub path: String,
    /// What to pick on the page, shown when the link is hovered, when it is not obvious.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
