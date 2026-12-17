use std::thread;

use usemcpkit_auth::{DeviceCode, DeviceTokenRequest, poll_device_token};

use super::log_event::log_event;
use super::log_level::LogLevel;
use super::web_app::WebApp;

/// Polls for the token of a device sign-in on its own thread and saves it when the user approves.
pub fn poll_in_background(app: &WebApp, name: &str, token_endpoint: &str, client_id: &str, code: DeviceCode) {
    let http = app.http.clone();
    let store = app.store.clone();
    let name = String::from(name);
    let token_endpoint = String::from(token_endpoint);
    let client_id = String::from(client_id);
    thread::spawn(move || {
        let request = DeviceTokenRequest {
            token_endpoint: &token_endpoint,
            client_id: &client_id,
            code: &code,
        };
        let saved = poll_device_token(&http, &request).and_then(|token| store.save_token(&name, token));
        match saved {
            Ok(()) => log_event(LogLevel::Info, Some(&name), "connected"),
            Err(error) => log_event(
                LogLevel::Warn,
                Some(&name),
                &format!("the sign-in did not finish: {error}"),
            ),
        }
    });
}
