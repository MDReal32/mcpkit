use url::Url;

use super::protected_resource::ProtectedResource;
use crate::AuthError;

/// Describes an MCP server that publishes no protected resource metadata, as MCP 2025-03-26 does: the server is its own
/// resource, it lists no scopes, and its authorization server is at the origin of its url.
pub fn origin_resource(resource_url: &str) -> Result<ProtectedResource, AuthError> {
    let url = Url::parse(resource_url)
        .map_err(|error| AuthError::Invalid(format!("{resource_url} is not a url: {error}")))?;
    Ok(ProtectedResource {
        resource: String::from(resource_url),
        authorization_servers: vec![url.origin().ascii_serialization()],
        scopes_supported: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_authorization_server_is_the_origin() {
        let resource = origin_resource("https://mcp.atlassian.com/v1/mcp").expect("resource");
        assert_eq!(resource.resource, "https://mcp.atlassian.com/v1/mcp");
        assert_eq!(resource.authorization_servers, ["https://mcp.atlassian.com"]);
        assert!(resource.scopes_supported.is_empty());
    }

    #[test]
    fn rejects_something_that_is_not_a_url() {
        assert!(origin_resource("not a url").is_err());
    }
}
