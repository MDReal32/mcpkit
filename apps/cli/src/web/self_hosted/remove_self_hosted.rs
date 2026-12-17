use super::self_hosted_products::self_hosted_products;
use crate::log::{LogLevel, log_event};
use crate::web::{WebApp, WebError};

/// Removes a self-hosted site and its tokens.
pub fn remove_self_hosted(app: &WebApp, server: &str, name: &str) -> Result<(), WebError> {
    self_hosted_products(app, server)?;
    if !app.store.remove_self_hosted(server, name)? {
        return Err(WebError::UnknownSite(String::from(name)));
    }
    log_event(LogLevel::Info, Some(server), &format!("self-hosted {name} removed"));
    Ok(())
}
