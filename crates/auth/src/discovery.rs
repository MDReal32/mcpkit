use crate::AuthorizationServer;
use crate::protected_resource::ProtectedResource;

/// What the sign-in learned about a server: its resource id, the scopes it lists and its authorization server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    pub resource: String,
    pub scopes: Vec<String>,
    pub server: AuthorizationServer,
}

impl Discovery {
    pub(crate) fn new(resource: ProtectedResource, server: AuthorizationServer) -> Self {
        Self {
            resource: resource.resource,
            scopes: resource.scopes_supported,
            server,
        }
    }
}
