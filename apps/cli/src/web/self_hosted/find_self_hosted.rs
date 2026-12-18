use super::clean_host::clean_host;
use super::find_form::FindForm;
use super::find_host::find_host;
use super::find_product::find_product;
use super::found_host::FoundHost;
use super::self_hosted_products::self_hosted_products;
use crate::web::{WebApp, WebError};

/// Looks up the host of one product of the add form while it is typed, before a token is given.
pub fn find_self_hosted(app: &WebApp, server: &str, body: &str) -> Result<FoundHost, WebError> {
    let products = self_hosted_products(app, server)?;
    let form: FindForm =
        serde_json::from_str(body).map_err(|error| WebError::BadRequest(format!("the form is not valid: {error}")))?;
    let product = find_product(products, &form.product)?;
    let host = clean_host(&form.host)?;
    find_host(&app.http, product, &host)
}
