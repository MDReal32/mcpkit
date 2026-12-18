use usemcpkit_auth::StoredHost;

use super::find_product::find_product;
use super::probe_host::probe_host;
use super::self_hosted_products::self_hosted_products;
use super::token_form::TokenForm;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Replaces the personal access token of one product of a self-hosted site, after the host accepts it.
pub fn replace_self_hosted_token(
    app: &WebApp,
    server: &str,
    name: &str,
    product_name: &str,
    body: &str,
) -> Result<(), WebError> {
    let product = find_product(self_hosted_products(app, server)?, product_name)?;
    let form: TokenForm =
        serde_json::from_str(body).map_err(|error| WebError::BadRequest(format!("the form is not valid: {error}")))?;
    let token = form.token.trim();
    if token.is_empty() {
        return Err(WebError::BadRequest(format!(
            "{} needs a personal access token",
            product.title
        )));
    }
    let stored = app
        .store
        .self_hosted(server)?
        .remove(name)
        .and_then(|mut site| site.remove(product_name))
        .ok_or_else(|| WebError::UnknownSite(format!("{name}/{product_name}")))?;
    let probed = probe_host(&app.http, product, &stored.host, token)?;
    app.store.save_self_hosted_product(
        server,
        name,
        product_name,
        StoredHost {
            host: stored.host,
            token: String::from(token),
            version: probed.version,
            mcp: probed.mcp,
        },
    )?;
    log_event(
        LogLevel::Info,
        Some(server),
        &format!("self-hosted {name}/{product_name} token replaced"),
    );
    Ok(())
}
