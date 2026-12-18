use serde::Serialize;

/// What a host that passed the check reported, and what would serve its tools.
#[derive(Debug, Serialize)]
pub struct CheckResult {
    pub version: String,
    pub tools: String,
}
