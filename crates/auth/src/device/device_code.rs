use serde::Deserialize;

use super::consts::DEFAULT_POLL_INTERVAL_SECONDS;

/// What the server answers when a device sign-in is started: the code the user enters and the code the app polls with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    #[serde(default = "default_interval")]
    pub interval: u64,
}

fn default_interval() -> u64 {
    DEFAULT_POLL_INTERVAL_SECONDS
}
