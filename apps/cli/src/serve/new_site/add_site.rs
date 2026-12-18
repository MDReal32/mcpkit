use std::thread;
use std::time::Duration;

use super::add_site_request::AddSiteRequest;
use super::add_site_url::add_site_url;
use super::bare_host::bare_host;
use super::consts::ADD_SITE_POLL_MILLISECONDS;
use super::pick_product::pick_product;
use super::read_form_session::read_form_session;
use super::request_form_session::request_form_session;
use crate::log::{LogLevel, log_event};
use crate::serve::sign_in::{ensure_web_app, open_browser};
use crate::serve::{Gateway, ServeError};
use crate::web::FormSessionState;

/// Opens the page's add form of a server prefilled with the request, and waits while the form is open: until the user
/// saves the site there, or closes the form, or it stops pinging. Returns the server id (`gitlab/company`). A host
/// already added gives its site's id, and a name already taken for the product an error, without opening anything. The
/// token is typed only in the page.
pub fn add_site(gateway: &Gateway, server: &str, request: &AddSiteRequest) -> Result<String, ServeError> {
    let definition = gateway.definition(server)?;
    let products = definition
        .self_hosted
        .as_deref()
        .ok_or_else(|| ServeError::AddSite(format!("{server} has no self-hosted sites")))?;
    let product = pick_product(server, products, request.product.as_deref()).map_err(ServeError::AddSite)?;
    if request.host.trim().is_empty() {
        return Err(ServeError::AddSite(String::from("the host is empty")));
    }
    let wanted = bare_host(&request.host);
    let sites = gateway.web.store.self_hosted(server)?;
    if let Some((name, _)) = sites.iter().find(|(_, hosts)| {
        hosts
            .get(&product.name)
            .is_some_and(|stored| bare_host(&stored.host) == wanted)
    }) {
        return Ok(format!("{}/{name}", product.name));
    }
    let asked_name = request.name.as_deref().map(str::trim);
    if let Some(taken) = asked_name.and_then(|name| sites.get(name)?.get(&product.name).map(|stored| (name, stored))) {
        return Err(ServeError::AddSite(format!(
            "{}/{} is already added for {}; pick another name",
            product.name, taken.0, taken.1.host
        )));
    }
    ensure_web_app(gateway);
    let session = request_form_session(gateway)?;
    let url = add_site_url(
        &gateway.web.origin,
        server,
        &session,
        &product.name,
        request.host.trim(),
        asked_name,
    );
    match open_browser(&url) {
        Ok(()) => log_event(LogLevel::Info, Some(server), "the add form is open in the browser"),
        Err(error) => log_event(
            LogLevel::Warn,
            Some(server),
            &format!("could not open the browser ({error}); open this url to add the site: {url}"),
        ),
    }
    loop {
        match read_form_session(gateway, &session)? {
            FormSessionState::Open => thread::sleep(Duration::from_millis(ADD_SITE_POLL_MILLISECONDS)),
            FormSessionState::Saved { site } => return Ok(format!("{}/{site}", product.name)),
            FormSessionState::Closed => {
                return Err(ServeError::AddSite(String::from(
                    "the add form was closed before the site was saved",
                )));
            }
        }
    }
}
