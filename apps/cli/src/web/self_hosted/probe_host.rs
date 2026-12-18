use reqwest::blocking::Client;
use usemcpkit_manifest::SelfHostedProduct;
use usemcpkit_upstream::UpstreamError;

use super::answers_mcp::answers_mcp;
use super::get_json::get_json;
use super::host_url::host_url;
use super::probed_host::ProbedHost;
use crate::web::WebError;

/// Checks a host with a token: whether its own MCP server answers it, whether its REST API takes it, and its version.
/// A token either accepts is good, since a token made only for MCP may not read the user. A host with no way to serve
/// its tools is refused. An MCP server that answers 404 to a token the REST API refuses too is one the admin turned off.
pub fn probe_host(http: &Client, product: &SelfHostedProduct, host: &str, token: &str) -> Result<ProbedHost, WebError> {
    let mcp_answer = product
        .mcp_path
        .as_ref()
        .map(|path| answers_mcp(http, &host_url(host, path), token));
    let mcp_turned_off = matches!(mcp_answer, Some(Err(UpstreamError::Status(404))));
    let mcp = mcp_answer.and_then(Result::ok);
    let user_accepted = get_json(http, &host_url(host, &product.user_path), Some(token))
        .is_ok_and(|user| user.get(&product.user_field).is_some());
    if !user_accepted && mcp.is_none() {
        if mcp_turned_off {
            return Err(WebError::McpTurnedOff(String::from(host)));
        }
        return Err(WebError::TokenRefused(String::from(host)));
    }
    let reported = get_json(http, &host_url(host, &product.version_path), Some(token))
        .ok()
        .and_then(|answer| answer[&product.version_field].as_str().map(String::from));
    let version = reported
        .or_else(|| mcp.as_ref().and_then(|answer| answer.server_version.clone()))
        .ok_or_else(|| WebError::Host {
            host: String::from(host),
            reason: format!("it did not tell its version at {}", product.version_path),
        })?;
    let served = mcp.is_some() || product.local_program.is_some() || product.uses_openapi(&version) == Some(true);
    if !served {
        return Err(WebError::UnsupportedVersion {
            host: String::from(host),
            product: product.title.clone(),
            version,
            needed: product.openapi_from.clone(),
        });
    }
    Ok(ProbedHost {
        version,
        mcp: mcp.is_some(),
    })
}
