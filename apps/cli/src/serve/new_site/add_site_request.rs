use serde::Deserialize;

/// What the code asks `codemode.addSite` to prefill in the add form.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddSiteRequest {
    pub host: String,
    pub name: Option<String>,
    /// The product the host runs; needed only when the server has more than one.
    pub product: Option<String>,
}
