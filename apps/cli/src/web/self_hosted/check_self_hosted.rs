use super::check_form::CheckForm;
use super::check_result::CheckResult;
use super::clean_host::clean_host;
use super::find_product::find_product;
use super::probe_host::probe_host;
use super::self_hosted_products::self_hosted_products;
use super::tools_of::tools_of;
use crate::web::{WebApp, WebError};

/// Checks one product of the add form, the host and its token, without saving anything.
pub fn check_self_hosted(app: &WebApp, server: &str, body: &str) -> Result<CheckResult, WebError> {
    let products = self_hosted_products(app, server)?;
    let form: CheckForm =
        serde_json::from_str(body).map_err(|error| WebError::BadRequest(format!("the form is not valid: {error}")))?;
    let product = find_product(products, &form.product)?;
    let host = clean_host(&form.host)?;
    let token = form.token.trim();
    if token.is_empty() {
        return Err(WebError::BadRequest(format!(
            "{} needs a personal access token",
            product.title
        )));
    }
    let probed = probe_host(&app.http, product, &host, token)?;
    Ok(CheckResult {
        tools: tools_of(products, &product.name, &probed.version, probed.mcp),
        version: probed.version,
    })
}
