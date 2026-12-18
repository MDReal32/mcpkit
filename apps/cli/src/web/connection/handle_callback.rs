use super::callback_location::callback_location;
use super::finish_connection::finish_connection;
use super::parse_callback_query::parse_callback_query;
use crate::log::{LogLevel, log_event};
use crate::web::WebApp;
use crate::web::http::WebResponse;

/// Answers the redirect of an authorization server: back to the server's page, with the error when the sign-in failed.
pub fn handle_callback(app: &WebApp, query: &str) -> WebResponse {
    let finished = finish_connection(app, &parse_callback_query(query));
    let server = finished.server.as_deref();
    match &finished.result {
        Ok(()) => log_event(LogLevel::Info, server, "connected"),
        Err(error) => log_event(LogLevel::Warn, server, &format!("sign-in failed: {error}")),
    }
    let location = callback_location(&finished.result, server);
    WebResponse::redirect(location).with_server(finished.server)
}
