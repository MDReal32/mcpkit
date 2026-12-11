use serde::{Deserialize, Serialize};

use crate::{Auth, Connect};

/// One server, described as data. The core reads it and never contains code for a single server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerDefinition {
    /// Stable id, unique across definitions.
    pub name: String,
    /// Name shown to the user.
    pub title: String,
    /// The section the server is listed under.
    pub section: String,
    /// How the core reaches the server.
    pub connect: Connect,
    /// How the user signs in.
    pub auth: Auth,
}
