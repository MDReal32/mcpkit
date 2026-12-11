use reqwest::blocking::Client;

use super::fetch_json::fetch_json;
use super::protected_resource::ProtectedResource;
use super::well_known_url::well_known_url;
use crate::{AuthError, AuthorizationServer, Discovery};

/// Finds the authorization server of an MCP server from its OAuth metadata.
pub fn discover(http: &Client, resource_url: &str) -> Result<Discovery, AuthError> {
    let resource: ProtectedResource = fetch_json(http, &well_known_url(resource_url, "oauth-protected-resource")?)?;
    let issuer = resource
        .authorization_servers
        .first()
        .ok_or(AuthError::Unsupported("an authorization server"))?;
    let server: AuthorizationServer = fetch_json(http, &well_known_url(issuer, "oauth-authorization-server")?)?;
    Ok(Discovery::new(resource, server))
}
