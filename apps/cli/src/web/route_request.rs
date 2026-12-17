use super::consts::{HTML_TYPE, INDEX_HTML, JSON_TYPE};
use super::handle_callback::handle_callback;
use super::server_rows::server_rows;
use super::start_connection::start_connection;
use super::web_app::WebApp;
use super::web_error::WebError;
use super::web_response::WebResponse;
use crate::consts::CALLBACK_PATH;

/// Picks the answer for a request.
pub fn route_request(app: &WebApp, method: &str, target: &str) -> WebResponse {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match (method, path) {
        ("GET", "/") => WebResponse::ok(HTML_TYPE, String::from(INDEX_HTML)),
        ("GET", "/api/servers") => respond(server_rows(app).map(|body| WebResponse::ok(JSON_TYPE, body))),
        ("GET", CALLBACK_PATH) => handle_callback(app, query),
        ("POST", _) => match connect_target(path) {
            Some(name) => respond(
                start_connection(app, name)
                    .map(|url| WebResponse::ok(JSON_TYPE, serde_json::json!({ "url": url }).to_string())),
            ),
            None => WebResponse::text(404, "not found"),
        },
        ("GET", _) => WebResponse::text(404, "not found"),
        _ => WebResponse::text(405, "method not allowed"),
    }
}

fn connect_target(path: &str) -> Option<&str> {
    path.strip_prefix("/api/servers/")?.strip_suffix("/connect")
}

fn respond(outcome: Result<WebResponse, WebError>) -> WebResponse {
    match outcome {
        Ok(response) => response,
        Err(error) => {
            let status = match error {
                WebError::UnknownServer(_) => 404,
                WebError::Auth(_) => 502,
                WebError::UnsupportedAuth(_) => 501,
                _ => 500,
            };
            WebResponse::text(status, &error.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::web::test_app::test_app;

    #[test]
    fn serves_the_page() {
        let (app, _) = test_app("page");
        let response = route_request(&app, "GET", "/");
        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "text/html; charset=utf-8");
        assert!(response.body.contains("<div id=\"app\">"));
    }

    #[test]
    fn lists_the_servers_as_not_connected_at_first() {
        let (app, _) = test_app("rows");
        let response = route_request(&app, "GET", "/api/servers");
        assert_eq!(response.content_type, "application/json");
        let rows: serde_json::Value = serde_json::from_str(&response.body).expect("json");
        assert_eq!(rows[0]["title"], "Cloudflare");
        assert_eq!(rows[0]["auth"], "OAuth (DCR)");
        assert_eq!(rows[0]["state"], "not connected");
        assert_eq!(
            rows[0]["permissionsUrl"],
            "https://dash.cloudflare.com/profile/access-management/authorization"
        );
    }

    #[test]
    fn answers_not_found_and_method_not_allowed() {
        let (app, _) = test_app("errors");
        assert_eq!(route_request(&app, "GET", "/missing").status, 404);
        assert_eq!(route_request(&app, "POST", "/").status, 404);
        assert_eq!(route_request(&app, "DELETE", "/").status, 405);
    }

    #[test]
    fn connecting_an_unknown_server_is_not_found() {
        let (app, _) = test_app("unknown");
        assert_eq!(route_request(&app, "POST", "/api/servers/nothing/connect").status, 404);
    }

    #[test]
    fn a_callback_with_an_unknown_state_goes_back_with_an_error() {
        let (app, _) = test_app("state");
        let response = route_request(&app, "GET", "/callback?code=c&state=forged");
        assert_eq!(response.status, 302);
        assert!(response.location.expect("location").starts_with("/?error="));
    }
}
