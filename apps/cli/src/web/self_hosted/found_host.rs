use serde::Serialize;

/// A host that answered like the product: its version, or `None` when it tells it only with a token (GitLab).
#[derive(Debug, Serialize)]
pub struct FoundHost {
    pub version: Option<String>,
}
