use serde::{Deserialize, Serialize};

/// How long usemcpkit waits on one service. A value that is not set means the default of usemcpkit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(object))]
pub struct Timeouts {
    /// How long a tool call waits for the user to finish the sign-in in the browser, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_in_seconds: Option<u32>,
    /// How long one request to the service may take, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_seconds: Option<u32>,
}
