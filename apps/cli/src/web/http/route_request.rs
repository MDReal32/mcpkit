use super::consts::{HTML_TYPE, INDEX_HTML, JSON_TYPE};
use super::web_response::WebResponse;
use crate::web::add_form::{close_form_session, form_session_state_of, open_form_session, ping_form_session};
use crate::web::connection::{CALLBACK_PATH, handle_callback, start_connection};
use crate::web::self_hosted::{
    add_self_hosted, check_self_hosted, find_self_hosted, remove_self_hosted, replace_self_hosted_token,
};
use crate::web::servers::server_rows;
use crate::web::{WebApp, WebError};

/// Picks the answer for a request.
pub fn route_request(app: &WebApp, method: &str, target: &str, body: &str) -> WebResponse {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if method == "GET" && path == CALLBACK_PATH {
        return handle_callback(app, query);
    }
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    match (method, segments.as_slice()) {
        ("GET", [""]) => WebResponse::ok(HTML_TYPE, String::from(INDEX_HTML)),
        ("GET", ["api", "servers"]) => respond(server_rows(app).map(|body| WebResponse::ok(JSON_TYPE, body))),
        ("POST", ["api", "servers", server, "connect"]) => respond(
            start_connection(app, server)
                .map(|url| WebResponse::ok(JSON_TYPE, serde_json::json!({ "url": url }).to_string())),
        ),
        ("POST", ["api", "form-sessions"]) => respond(
            open_form_session(app).map(|id| WebResponse::ok(JSON_TYPE, serde_json::json!({ "id": id }).to_string())),
        ),
        ("GET", ["api", "form-sessions", id]) => respond(
            form_session_state_of(app, id)
                .and_then(|state| Ok(WebResponse::ok(JSON_TYPE, serde_json::to_string(&state)?))),
        ),
        ("POST", ["api", "form-sessions", id, "ping"]) => respond(ping_form_session(app, id).map(done)),
        ("POST", ["api", "form-sessions", id, "close"]) => respond(close_form_session(app, id).map(done)),
        ("POST", ["api", "servers", server, "self-hosted", "find"]) => respond(
            find_self_hosted(app, server, body)
                .and_then(|found| Ok(WebResponse::ok(JSON_TYPE, serde_json::to_string(&found)?))),
        ),
        ("POST", ["api", "servers", server, "self-hosted", "check"]) => respond(
            check_self_hosted(app, server, body)
                .and_then(|result| Ok(WebResponse::ok(JSON_TYPE, serde_json::to_string(&result)?))),
        ),
        ("POST", ["api", "servers", server, "self-hosted"]) => respond(add_self_hosted(app, server, body).map(done)),
        ("PUT", ["api", "servers", server, "self-hosted", name, product, "token"]) => {
            respond(replace_self_hosted_token(app, server, name, product, body).map(done))
        }
        ("DELETE", ["api", "servers", server, "self-hosted", name]) => {
            respond(remove_self_hosted(app, server, name).map(done))
        }
        ("GET" | "POST" | "PUT" | "DELETE", _) => WebResponse::text(404, "not found"),
        _ => WebResponse::text(405, "method not allowed"),
    }
}

fn done(_: ()) -> WebResponse {
    WebResponse::ok(JSON_TYPE, String::from("{}"))
}

fn respond(outcome: Result<WebResponse, WebError>) -> WebResponse {
    match outcome {
        Ok(response) => response,
        Err(error) => {
            let status = match error {
                WebError::UnknownServer(_) | WebError::UnknownSite(_) | WebError::UnknownFormSession => 404,
                WebError::BadRequest(_) | WebError::TokenRefused(_) | WebError::McpTurnedOff(_) => 400,
                WebError::Auth(_) | WebError::Host { .. } => 502,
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
    use crate::web::test_app;

    #[test]
    fn serves_the_page() {
        let (app, _) = test_app("page");
        let response = route_request(&app, "GET", "/", "");
        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "text/html; charset=utf-8");
        assert!(response.body.contains("<div id=\"app\">"));
    }

    #[test]
    fn lists_the_servers_as_not_connected_at_first() {
        let (app, _) = test_app("rows");
        let response = route_request(&app, "GET", "/api/servers", "");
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
        assert_eq!(route_request(&app, "GET", "/missing", "").status, 404);
        assert_eq!(route_request(&app, "POST", "/", "").status, 404);
        assert_eq!(route_request(&app, "PATCH", "/", "").status, 405);
    }

    #[test]
    fn connecting_an_unknown_server_is_not_found() {
        let (app, _) = test_app("unknown");
        assert_eq!(
            route_request(&app, "POST", "/api/servers/nothing/connect", "").status,
            404
        );
    }

    fn self_hosted_app(label: &str) -> WebApp {
        let (app, _) = test_app(label);
        let definition = usemcpkit_manifest::parse_definition(
            r#"
name = "rovo"
title = "Rovo (Atlassian)"
section = "orgs/atlassian"

[connect]
type = "remote"
url = "https://mcp.atlassian.com/v2/mcp"

[auth]
type = "dcr"

[[self_hosted]]
name = "jira"
title = "Jira"
site_title = "Jira Data Center"
version_path = "/rest/applinks/1.0/manifest"
version_field = "version"
user_path = "/rest/api/2/myself"
user_field = "name"
openapi_from = "10.0"

[[self_hosted.token_pages]]
title = "Create a personal access token"
path = "/secure/ViewProfile.jspa"

[self_hosted.local_program]
package = "mcp-atlassian"
version = "0.24.10"
executable = "mcp-atlassian"
url_variable = "JIRA_URL"
token_variable = "JIRA_PERSONAL_TOKEN"
"#,
        )
        .expect("definition");
        WebApp::new(
            vec![definition],
            app.store,
            app.http,
            None,
            String::from("http://127.0.0.1:4780"),
        )
    }

    /// A Jira host on 9.4.3 that accepts only the token `good`, answering `requests` requests.
    fn fake_jira(requests: usize) -> (String, std::thread::JoinHandle<()>) {
        let server = tiny_http::Server::http("127.0.0.1:0").expect("bind");
        let host = format!("http://{}", server.server_addr().to_ip().expect("ip"));
        let handle = std::thread::spawn(move || {
            for _ in 0..requests {
                let request = server.recv().expect("request");
                let token = request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("Authorization"))
                    .map(|header| header.value.to_string());
                let (status, body) = match (request.url(), token.as_deref()) {
                    ("/rest/applinks/1.0/manifest", _) => (200, r#"{"version":"9.4.3"}"#),
                    ("/rest/api/2/myself", Some("Bearer good")) => (200, r#"{"name":"user"}"#),
                    _ => (401, "{}"),
                };
                request
                    .respond(tiny_http::Response::from_string(body).with_status_code(status))
                    .expect("respond");
            }
        });
        (host, handle)
    }

    #[test]
    fn a_form_session_ends_with_the_saved_site_or_a_close() {
        let app = self_hosted_app("form-session");
        let (host, handle) = fake_jira(2);
        let open = |app: &WebApp| {
            let opened = route_request(app, "POST", "/api/form-sessions", "");
            let answer: serde_json::Value = serde_json::from_str(&opened.body).expect("json");
            String::from(answer["id"].as_str().expect("id"))
        };
        let state = |id: &str| route_request(&app, "GET", &format!("/api/form-sessions/{id}"), "");

        let saved = open(&app);
        assert_eq!(
            route_request(&app, "POST", &format!("/api/form-sessions/{saved}/ping"), "").status,
            200
        );
        assert_eq!(state(&saved).body, r#"{"state":"open"}"#);
        let form = serde_json::json!({
            "name": "cybernet",
            "products": { "jira": { "host": host, "token": "good" } },
            "session": saved,
        });
        let added = route_request(&app, "POST", "/api/servers/rovo/self-hosted", &form.to_string());
        assert_eq!(added.status, 200, "{}", added.body);
        handle.join().expect("fake host");
        route_request(&app, "POST", &format!("/api/form-sessions/{saved}/close"), "");
        assert_eq!(state(&saved).body, r#"{"state":"saved","site":"cybernet"}"#);
        assert_eq!(state(&saved).status, 404);

        let closed = open(&app);
        route_request(&app, "POST", &format!("/api/form-sessions/{closed}/close"), "");
        assert_eq!(state(&closed).body, r#"{"state":"closed"}"#);
    }

    #[test]
    fn finds_a_host_before_its_token() {
        let app = self_hosted_app("find");
        let (host, handle) = fake_jira(1);
        let find = |host: &str| {
            let body = serde_json::json!({ "product": "jira", "host": host }).to_string();
            route_request(&app, "POST", "/api/servers/rovo/self-hosted/find", &body)
        };
        let found = find(&host);
        assert_eq!(found.status, 200, "{}", found.body);
        assert_eq!(found.body, r#"{"version":"9.4.3"}"#);
        handle.join().expect("fake host");
        assert_eq!(find("http://127.0.0.1:1").status, 502);
    }

    #[test]
    fn adds_lists_replaces_and_removes_a_self_hosted_site() {
        let app = self_hosted_app("self-hosted");
        let (host, handle) = fake_jira(8);
        let form = |token: &str| {
            serde_json::json!({ "name": "cybernet", "products": { "jira": { "host": host, "token": token } } })
                .to_string()
        };

        let check = |token: &str| {
            let body = serde_json::json!({ "product": "jira", "host": host, "token": token }).to_string();
            route_request(&app, "POST", "/api/servers/rovo/self-hosted/check", &body)
        };
        let checked = check("good");
        assert_eq!(checked.status, 200, "{}", checked.body);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&checked.body).expect("json"),
            serde_json::json!({ "version": "9.4.3", "tools": "mcp-atlassian (local)" })
        );
        assert_eq!(check("bad").status, 400);

        let refused = route_request(&app, "POST", "/api/servers/rovo/self-hosted", &form("bad"));
        assert_eq!(refused.status, 400, "{}", refused.body);
        assert!(refused.body.contains("did not accept"), "{}", refused.body);

        let added = route_request(&app, "POST", "/api/servers/rovo/self-hosted", &form("good"));
        assert_eq!(added.status, 200, "{}", added.body);
        let again = route_request(&app, "POST", "/api/servers/rovo/self-hosted", &form("good"));
        assert_eq!(again.status, 400);

        let rows = route_request(&app, "GET", "/api/servers", "");
        assert!(!rows.body.contains("good"), "the token reached the page: {}", rows.body);
        let rows: serde_json::Value = serde_json::from_str(&rows.body).expect("json");
        let site = &rows[0]["selfHosted"]["sites"][0];
        assert_eq!(site["name"], "cybernet");
        assert_eq!(site["hosts"][0]["version"], "9.4.3");
        assert_eq!(site["hosts"][0]["tools"], "mcp-atlassian (local)");
        assert_eq!(
            rows[0]["selfHosted"]["products"][0]["tokenPages"][0]["path"],
            "/secure/ViewProfile.jspa"
        );

        let replaced = route_request(
            &app,
            "PUT",
            "/api/servers/rovo/self-hosted/cybernet/jira/token",
            r#"{"token":"good"}"#,
        );
        assert_eq!(replaced.status, 200, "{}", replaced.body);
        handle.join().expect("fake host");

        assert_eq!(
            route_request(&app, "DELETE", "/api/servers/rovo/self-hosted/cybernet", "").status,
            200
        );
        assert_eq!(
            route_request(&app, "DELETE", "/api/servers/rovo/self-hosted/cybernet", "").status,
            404
        );
    }

    #[test]
    fn refuses_a_bad_self_hosted_form() {
        let app = self_hosted_app("self-hosted-form");
        let post = |body: &str| route_request(&app, "POST", "/api/servers/rovo/self-hosted", body).status;
        assert_eq!(post("not json"), 400);
        assert_eq!(post(r#"{"name":"Cyber Net","products":{}}"#), 400);
        assert_eq!(post(r#"{"name":"cybernet","products":{}}"#), 400);
        assert_eq!(
            post(r#"{"name":"cybernet","products":{"bamboo":{"host":"x.org","token":"t"}}}"#),
            400
        );
        assert_eq!(
            post(r#"{"name":"cybernet","products":{"jira":{"host":"x.org","token":" "}}}"#),
            400
        );
        assert_eq!(
            route_request(&app, "POST", "/api/servers/cloudflare/self-hosted", "{}").status,
            404
        );
    }

    #[test]
    fn a_callback_with_an_unknown_state_goes_back_with_an_error() {
        let (app, _) = test_app("state");
        let response = route_request(&app, "GET", "/callback?code=c&state=forged", "");
        assert_eq!(response.status, 302);
        assert!(response.location.expect("location").starts_with("/?error="));
    }
}
