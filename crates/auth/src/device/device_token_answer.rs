use serde::Deserialize;

/// One answer of the token endpoint during a device sign-in: a token, or the reason there is none yet. Some servers
/// send the reason with status 200 and others with 400, so the body decides.
#[derive(Debug, Deserialize)]
pub struct DeviceTokenAnswer {
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub token_type: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u64>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}
