use super::complete_connection::complete_connection;
use super::take_pending::take_pending;
use super::web_app::WebApp;
use super::web_error::WebError;

/// The query of the redirect the authorization server sends the user back with.
#[derive(Debug, Default)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub iss: Option<String>,
    pub error_description: Option<String>,
}

/// How a redirect ended, and which server it was for when that is known.
#[derive(Debug)]
pub struct FinishedConnection {
    pub server: Option<String>,
    pub result: Result<(), WebError>,
}

/// Finishes a sign-in: checks the state, trades the code for a token and saves it. The server is found from the
/// state, so a redirect with an unknown state has none.
pub fn finish_connection(app: &WebApp, query: &CallbackQuery) -> FinishedConnection {
    let pending = match take_pending(app, query) {
        Ok(pending) => pending,
        Err(error) => {
            return FinishedConnection {
                server: None,
                result: Err(error),
            };
        }
    };
    FinishedConnection {
        result: complete_connection(app, &pending, query),
        server: Some(pending.server),
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use tiny_http::{Header, Response, Server};

    use super::*;
    use crate::web::pending_connection::PendingConnection;
    use crate::web::server_rows::server_rows;
    use crate::web::test_app::test_app;

    fn pending(token_endpoint: &str) -> PendingConnection {
        PendingConnection {
            server: String::from("cloudflare"),
            token_endpoint: String::from(token_endpoint),
            client_id: String::from("client-1"),
            redirect_uri: String::from("http://127.0.0.1:4780/callback"),
            issuer: String::from("https://mcp.cloudflare.com"),
            iss_required: false,
            verifier: String::from("verifier"),
            resource: String::from("https://mcp.cloudflare.com/mcp"),
        }
    }

    fn query(code: Option<&str>, state: &str) -> CallbackQuery {
        CallbackQuery {
            code: code.map(String::from),
            state: Some(String::from(state)),
            ..CallbackQuery::default()
        }
    }

    #[test]
    fn saves_the_token_and_the_server_becomes_connected() {
        let (app, folder) = test_app("finish");
        let server = Server::http("127.0.0.1:0").expect("bind");
        let endpoint = format!("http://{}/token", server.server_addr().to_ip().expect("ip"));
        let handle = thread::spawn(move || {
            let request = server.recv().expect("request");
            let header = Header::from_bytes("Content-Type", "application/json").expect("header");
            request
                .respond(
                    Response::from_string(r#"{"access_token":"tok","token_type":"Bearer","expires_in":3600}"#)
                        .with_header(header),
                )
                .expect("respond");
        });
        app.pending
            .lock()
            .expect("lock")
            .insert(String::from("s1"), pending(&endpoint));

        let finished = finish_connection(&app, &query(Some("code"), "s1"));
        handle.join().expect("fake server");

        assert_eq!(finished.server.as_deref(), Some("cloudflare"));
        finished.result.expect("finished");
        assert_eq!(
            app.store
                .token("cloudflare")
                .expect("read")
                .expect("token")
                .access_token,
            "tok"
        );
        let rows: serde_json::Value = serde_json::from_str(&server_rows(&app).expect("rows")).expect("json");
        assert_eq!(rows[0]["state"], "connected");
        assert!(app.pending.lock().expect("lock").is_empty());
        std::fs::remove_dir_all(folder).expect("clean up");
    }

    #[test]
    fn a_state_can_be_used_only_once_and_the_server_is_known_from_it() {
        let (app, _) = test_app("once");
        app.pending
            .lock()
            .expect("lock")
            .insert(String::from("s1"), pending("http://127.0.0.1:1/token"));
        let denied = CallbackQuery {
            error: Some(String::from("access_denied")),
            ..query(None, "s1")
        };
        let first = finish_connection(&app, &denied);
        assert_eq!(first.server.as_deref(), Some("cloudflare"));
        assert!(matches!(first.result, Err(WebError::Denied(_))));

        let second = finish_connection(&app, &query(Some("c"), "s1"));
        assert_eq!(second.server, None);
        assert!(matches!(second.result, Err(WebError::UnknownState)));
    }

    #[test]
    fn a_redirect_without_a_state_is_refused() {
        let (app, _) = test_app("nostate");
        let finished = finish_connection(&app, &CallbackQuery::default());
        assert!(matches!(finished.result, Err(WebError::MissingParameter("state"))));
    }

    #[test]
    fn a_redirect_from_another_issuer_is_refused_before_any_exchange() {
        let (app, _) = test_app("iss");
        app.pending
            .lock()
            .expect("lock")
            .insert(String::from("s1"), pending("http://127.0.0.1:1/token"));
        let forged = CallbackQuery {
            iss: Some(String::from("https://evil.example")),
            ..query(Some("c"), "s1")
        };
        let finished = finish_connection(&app, &forged);
        assert!(matches!(finished.result, Err(WebError::IssuerMismatch)));
        assert_eq!(finished.server.as_deref(), Some("cloudflare"));
    }
}
