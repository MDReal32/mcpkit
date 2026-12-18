use serde::{Deserialize, Serialize};

use crate::{Auth, Connect, Permissions, SelfHostedProduct, Timeouts};

/// One server, described as data. The core reads it and never contains code for a single server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(object))]
pub struct ServerDefinition {
    /// Stable id, unique across definitions.
    pub name: String,
    /// Name shown to the user.
    pub title: String,
    /// The section the server is listed under, with its deeper levels separated by `/` (`orgs/atlassian`).
    pub section: String,
    /// How the core reaches the server.
    pub connect: Connect,
    /// How the user signs in.
    pub auth: Auth,
    /// Where the user manages what the server may do. Not set means no link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// How long to wait on this service. Not set means the defaults of usemcpkit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeouts: Option<Timeouts>,
    /// The products users also run on their own host. Not set means the service is reached only at `connect`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub self_hosted: Option<Vec<SelfHostedProduct>>,
}

impl ServerDefinition {
    /// How long a tool call waits for the sign-in, when the definition says so.
    pub fn sign_in_seconds(&self) -> Option<u64> {
        self.timeouts
            .as_ref()
            .and_then(|timeouts| timeouts.sign_in_seconds)
            .map(u64::from)
    }

    /// How long one request to the service may take, when the definition says so.
    pub fn request_seconds(&self) -> Option<u64> {
        self.timeouts
            .as_ref()
            .and_then(|timeouts| timeouts.request_seconds)
            .map(u64::from)
    }
}
