use usemcpkit_auth::StoredHost;
use usemcpkit_manifest::is_valid_name;

use super::clean_host::clean_host;
use super::find_product::find_product;
use super::probe_host::probe_host;
use super::self_hosted_form::SelfHostedForm;
use super::self_hosted_products::self_hosted_products;
use crate::log::{LogLevel, log_event};
use crate::web::add_form::update_form_session;
use crate::web::{WebApp, WebError};

/// Adds a self-hosted site to a server, or more products to a site of that name: every product the form has is probed
/// with its token before anything is saved. A product the site already has is refused.
pub fn add_self_hosted(app: &WebApp, server: &str, body: &str) -> Result<(), WebError> {
    let products = self_hosted_products(app, server)?;
    let form: SelfHostedForm =
        serde_json::from_str(body).map_err(|error| WebError::BadRequest(format!("the form is not valid: {error}")))?;
    let name = form.name.trim();
    if !is_valid_name(name) {
        return Err(WebError::BadRequest(format!(
            "{name} must be lowercase letters, digits and dashes, starting with a letter"
        )));
    }
    if form.products.is_empty() {
        return Err(WebError::BadRequest(String::from("add at least one host")));
    }
    let mut site = app.store.self_hosted(server)?.remove(name).unwrap_or_default();
    for (product_name, entry) in &form.products {
        let product = find_product(products, product_name)?;
        if site.contains_key(product_name) {
            return Err(WebError::BadRequest(format!("{name} already has {}", product.title)));
        }
        let host = clean_host(&entry.host)?;
        let token = entry.token.trim();
        if token.is_empty() {
            return Err(WebError::BadRequest(format!(
                "{} needs a personal access token",
                product.title
            )));
        }
        let probed = probe_host(&app.http, product, &host, token)?;
        site.insert(
            product_name.clone(),
            StoredHost {
                host,
                token: String::from(token),
                version: probed.version,
                mcp: probed.mcp,
            },
        );
    }
    app.store.save_self_hosted(server, name, site)?;
    log_event(LogLevel::Info, Some(server), &format!("self-hosted {name} added"));
    if let Some(session) = &form.session
        && let Err(error) = update_form_session(app, session, |open| open.saved = Some(String::from(name)))
    {
        log_event(
            LogLevel::Warn,
            Some(server),
            &format!("the waiting call was not told about {name}: {error}"),
        );
    }
    Ok(())
}
