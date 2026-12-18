use std::io::{self, Read};

use tiny_http::{Header, Request, Response, Server};

use super::consts::BODY_LIMIT_BYTES;
use super::request_server::request_server;
use super::route_request::route_request;
use super::web_response::WebResponse;
use crate::log::{LogLevel, log_event};
use crate::web::WebApp;

/// Answers the requests of a bound server until it stops. Blocks.
pub fn serve_requests(server: Server, app: &WebApp) {
    for mut request in server.incoming_requests() {
        let mut body = String::new();
        let response = match request.as_reader().take(BODY_LIMIT_BYTES).read_to_string(&mut body) {
            Ok(_) => route_request(app, request.method().as_str(), request.url(), &body),
            Err(error) => WebResponse::text(400, &format!("the request body could not be read: {error}")),
        };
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
