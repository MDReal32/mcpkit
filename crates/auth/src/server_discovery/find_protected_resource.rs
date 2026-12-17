use reqwest::StatusCode;
use reqwest::blocking::Client;

use super::fetch_json::fetch_json;
use super::origin_resource::origin_resource;
use super::protected_resource::ProtectedResource;
use super::well_known_url::well_known_url;
use crate::AuthError;

/// Reads the protected resource metadata of an MCP server. A server that has none (MCP 2025-03-26) is described from its
/// url instead.
pub fn find_protected_resource(http: &Client, resource_url: &str) -> Result<ProtectedResource, AuthError> {
    match fetch_json(http, &well_known_url(resource_url, "oauth-protected-resource")?) {
        Err(AuthError::Status { status, .. }) if status == StatusCode::NOT_FOUND.as_u16() => {
            origin_resource(resource_url)
        }
        result => result,
    }
}
