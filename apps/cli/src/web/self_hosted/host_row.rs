use serde::Serialize;

/// One product of a self-hosted site. The token is never sent to the page.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostRow {
    pub product: String,
    pub host: String,
    pub version: String,
    /// What serves its tools: the published OpenAPI file, or the local program.
    pub tools: String,
    pub state: &'static str,
}
