use usemcpkit_manifest::{Auth, Connect};

use super::copy_to_clipboard::copy_to_clipboard;
use super::start_device_connection::start_device_connection;
use super::start_redirect_connection::start_redirect_connection;
use super::web_app::WebApp;
use super::web_error::WebError;

/// Starts the sign-in of a server and returns the url the user must open.
pub fn start_connection(app: &WebApp, name: &str) -> Result<String, WebError> {
    let definition = app
        .definitions
        .iter()
        .find(|definition| definition.name == name)
        .ok_or_else(|| WebError::UnknownServer(String::from(name)))?;
    let Connect::Remote { url } = &definition.connect;
    match &definition.auth {
        Auth::Dcr => start_redirect_connection(app, name, url),
        Auth::DeviceFlow { .. } => start_device_connection(app, name, &definition.auth, &copy_to_clipboard),
    }
}
