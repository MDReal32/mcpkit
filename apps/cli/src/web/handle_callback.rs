use url::form_urlencoded;

use super::finish_connection::finish_connection;
use super::log_event::log_event;
use super::log_level::LogLevel;
use super::parse_callback_query::parse_callback_query;
use super::web_app::WebApp;
use super::web_response::WebResponse;

/// Answers the redirect of an authorization server: back to the page, with the error when the sign-in failed.
pub fn handle_callback(app: &WebApp, query: &str) -> WebResponse {
    let finished = finish_connection(app, &parse_callback_query(query));
    let server = finished.server.as_deref();
    let location = match &finished.result {
        Ok(()) => {
            log_event(LogLevel::Info, server, "connected");
            String::from("/")
        }
        Err(error) => {
            log_event(LogLevel::Warn, server, &format!("sign-in failed: {error}"));
            format!(
                "/?error={}",
                form_urlencoded::byte_serialize(error.to_string().as_bytes()).collect::<String>()
            )
        }
    };
    WebResponse::redirect(location).with_server(finished.server)
}
