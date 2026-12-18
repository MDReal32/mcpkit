use usemcpkit_manifest::SelfHostedProduct;

use crate::web::{WebApp, WebError};

/// The self-hosted products of a server, or an error when the server has none.
pub fn self_hosted_products<'a>(app: &'a WebApp, server: &str) -> Result<&'a [SelfHostedProduct], WebError> {
    let definition = app
        .definitions
        .iter()
        .find(|definition| definition.name == server)
        .ok_or_else(|| WebError::UnknownServer(String::from(server)))?;
    definition
        .self_hosted
        .as_deref()
        .ok_or_else(|| WebError::BadRequest(format!("{server} has no self-hosted hosts")))
}
