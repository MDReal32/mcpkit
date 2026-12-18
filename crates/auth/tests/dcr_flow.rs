use std::sync::{Arc, Mutex};
use std::thread;

use reqwest::blocking::Client;
use tiny_http::{Header, Response, Server};
use url::Url;
use usemcpkit_auth::{
    ClientDetails, CodeExchange, TokenRefresh, build_authorization_request, discover, exchange_code, refresh_token,
    register_client,
};

const REDIRECT_URI: &str = "http://127.0.0.1:4780/callback";

type Seen = Arc<Mutex<Vec<(String, String)>>>;

fn json_header() -> Header {
    Header::from_bytes("Content-Type", "application/json").expect("header")
}

fn start_fake_server(requests: usize) -> (String, Seen, thread::JoinHandle<()>) {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
    let seen: Seen = Arc::default();
    let recorded = Arc::clone(&seen);
    let origin = base.clone();
    let handle = thread::spawn(move || {
        for _ in 0..requests {
            let mut request = server.recv().expect("request");
            let mut body = String::new();
            request.as_reader().read_to_string(&mut body).expect("body");
            let path = request.url().to_owned();
            recorded.lock().expect("lock").push((path.clone(), body));
            let (status, answer) = match path.as_str() {
                "/.well-known/oauth-protected-resource/mcp" => (
                    200,
                    format!(
                        r#"{{"resource":"{origin}/mcp","authorization_servers":["{origin}"],"scopes_supported":["user:read","account:read"]}}"#
                    ),
                ),
                "/.well-known/oauth-authorization-server" => (
                    200,
                    format!(
                        r#"{{"issuer":"{origin}","authorization_endpoint":"{origin}/authorize","token_endpoint":"{origin}/token","registration_endpoint":"{origin}/register"}}"#
                    ),
                ),
                "/register" => (201, String::from(r#"{"client_id":"client-1"}"#)),
                "/token" => (
                    200,
                    String::from(
                        r#"{"access_token":"tok","token_type":"Bearer","expires_in":3600,"refresh_token":"ref","scope":"user:read account:read"}"#,
                    ),
                ),
                _ => (404, String::new()),
            };
            request
                .respond(
                    Response::from_string(answer)
                        .with_status_code(status)
                        .with_header(json_header()),
                )
                .expect("respond");
        }
    });
    (base, seen, handle)
}

#[test]
fn signs_in_with_dynamic_client_registration() {
    let (base, seen, handle) = start_fake_server(4);
    let http = Client::new();

    let discovery = discover(&http, &format!("{base}/mcp")).expect("discover");
    assert_eq!(discovery.resource, format!("{base}/mcp"));
    assert_eq!(discovery.scopes, ["user:read", "account:read"]);

    let details = ClientDetails {
        client_uri: Some(String::from("https://example.org/app")),
        ..ClientDetails::default()
    };
    let registration_endpoint = discovery
        .server
        .registration_endpoint
        .clone()
        .expect("registration endpoint");
    let client = register_client(&http, &registration_endpoint, REDIRECT_URI, Some(&details)).expect("register");
    assert_eq!(client.client_id, "client-1");

    let request = build_authorization_request(
        &discovery.server,
        &client.client_id,
        REDIRECT_URI,
        &discovery.resource,
        &discovery.scopes,
    )
    .expect("authorization request");
    let url = Url::parse(&request.url).expect("authorization url");
    let query: Vec<(String, String)> = url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    let value = |name: &str| {
        query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    assert_eq!(value("response_type"), Some("code"));
    assert_eq!(value("client_id"), Some("client-1"));
    assert_eq!(value("redirect_uri"), Some(REDIRECT_URI));
    assert_eq!(value("code_challenge_method"), Some("S256"));
    assert_eq!(value("resource"), Some(discovery.resource.as_str()));
    assert_eq!(value("scope"), Some("user:read account:read"));
    assert_eq!(value("state"), Some(request.state.as_str()));

    let exchange = CodeExchange {
        token_endpoint: &discovery.server.token_endpoint,
        client_id: &client.client_id,
        redirect_uri: REDIRECT_URI,
        code: "the-code",
        verifier: &request.verifier,
        resource: &discovery.resource,
    };
    let token = exchange_code(&http, &exchange, 1000).expect("token");
    assert_eq!(token.access_token, "tok");
    assert_eq!(token.expires_at, Some(4600));
    assert_eq!(token.client_id.as_deref(), Some("client-1"));
    assert_eq!(token.refresh_token.as_deref(), Some("ref"));

    handle.join().expect("fake server");
    let seen = seen.lock().expect("lock");
    let registration = &seen
        .iter()
        .find(|(path, _)| path == "/register")
        .expect("registration")
        .1;
    assert!(registration.contains(REDIRECT_URI));
    assert!(registration.contains("\"client_uri\":\"https://example.org/app\""));
    assert!(registration.contains("\"token_endpoint_auth_method\":\"none\""));
    let token_request = &seen.iter().find(|(path, _)| path == "/token").expect("token request").1;
    assert!(token_request.contains("grant_type=authorization_code"));
    assert!(token_request.contains("code=the-code"));
    assert!(token_request.contains(&format!("code_verifier={}", request.verifier)));
    assert!(token_request.contains("resource="));
}

#[test]
fn a_server_without_registration_cannot_use_this_flow() {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
    let origin = base.clone();
    let handle = thread::spawn(move || {
        for _ in 0..2 {
            let request = server.recv().expect("request");
            let answer = if request.url().contains("protected-resource") {
                format!(r#"{{"resource":"{origin}/mcp","authorization_servers":["{origin}"]}}"#)
            } else {
                format!(
                    r#"{{"issuer":"{origin}","authorization_endpoint":"{origin}/a","token_endpoint":"{origin}/t"}}"#
                )
            };
            request
                .respond(Response::from_string(answer).with_header(json_header()))
                .expect("respond");
        }
    });
    let discovery = discover(&Client::new(), &format!("{base}/mcp")).expect("discover");
    handle.join().expect("fake server");
    assert_eq!(discovery.server.registration_endpoint, None);
}

#[test]
fn a_server_without_resource_metadata_is_signed_in_at_its_origin() {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
    let origin = base.clone();
    let handle = thread::spawn(move || {
        for _ in 0..2 {
            let request = server.recv().expect("request");
            let response = if request.url() == "/.well-known/oauth-authorization-server" {
                Response::from_string(format!(
                    r#"{{"issuer":"{origin}","authorization_endpoint":"{origin}/v1/authorize","token_endpoint":"{origin}/v1/token","registration_endpoint":"{origin}/v1/register"}}"#
                ))
            } else {
                Response::from_string("Not Found").with_status_code(404)
            };
            request.respond(response.with_header(json_header())).expect("respond");
        }
    });
    let discovery = discover(&Client::new(), &format!("{base}/v1/mcp")).expect("discover");
    handle.join().expect("fake server");
    assert_eq!(discovery.resource, format!("{base}/v1/mcp"));
    assert!(discovery.scopes.is_empty());
    assert_eq!(discovery.server.issuer, base);
    assert_eq!(discovery.server.token_endpoint, format!("{base}/v1/token"));
}

#[test]
fn renews_a_token_with_the_refresh_token() {
    let (base, seen, handle) = start_fake_server(1);
    let refresh = TokenRefresh {
        token_endpoint: &format!("{base}/token"),
        client_id: "client-1",
        refresh_token: "old-refresh",
        resource: "https://example.org/mcp",
    };
    let token = refresh_token(&Client::new(), &refresh, 1000).expect("refresh");
    assert_eq!(token.access_token, "tok");
    assert_eq!(token.refresh_token.as_deref(), Some("ref"));
    assert_eq!(token.expires_at, Some(4600));
    assert_eq!(token.client_id.as_deref(), Some("client-1"));
    handle.join().expect("fake server");
    let body = &seen.lock().expect("lock")[0].1;
    assert!(body.contains("grant_type=refresh_token"));
    assert!(body.contains("refresh_token=old-refresh"));
    assert!(body.contains("client_id=client-1"));
}
