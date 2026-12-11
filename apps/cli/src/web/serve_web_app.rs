use std::error::Error;
use std::io;

use tiny_http::{Header, Request, Response, Server};

use super::log_event::log_event;
use super::log_level::LogLevel;
use super::request_server::request_server;
use super::route_request::route_request;
use super::web_app::WebApp;
use super::web_response::WebResponse;

/// Serves the permissions web app until the process stops. Blocks.
pub fn serve_web_app(address: &str, app: &WebApp) -> Result<(), Box<dyn Error + Send + Sync>> {
    let server = Server::http(address)?;
    for request in server.incoming_requests() {
        let response = route_request(app, request.method().as_str(), request.url());
        let path = request.url().split('?').next().unwrap_or("/");
        let level = if response.status < 400 {
            LogLevel::Info
        } else {
            LogLevel::Warn
        };
        log_event(
            level,
            response.server.as_deref().or_else(|| request_server(path)),
            &format!("{} {path} {}", request.method(), response.status),
        );
        if let Err(error) = send(request, response) {
            eprintln!("could not answer a request: {error}");
        }
    }
    Ok(())
}

fn send(request: Request, answer: WebResponse) -> io::Result<()> {
    let mut response = Response::from_string(answer.body)
        .with_status_code(answer.status)
        .with_header(header("Content-Type", answer.content_type)?);
    if let Some(location) = &answer.location {
        response = response.with_header(header("Location", location)?);
    }
    request.respond(response)
}

fn header(name: &str, value: &str) -> io::Result<Header> {
    Header::from_bytes(name, value).map_err(|()| io::Error::other(format!("{name} is not a valid header")))
}
