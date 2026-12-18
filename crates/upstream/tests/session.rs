use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use reqwest::blocking::Client;
use serde_json::{Value, json};
use tiny_http::{Header, Response, Server};
use usemcpkit_upstream::{McpSession, UpstreamClient, UpstreamError};

type Seen = Arc<Mutex<Vec<(String, Option<String>, Option<String>)>>>;

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("header")
}

fn find(request: &tiny_http::Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.to_string())
}

/// A fake MCP server: json for `initialize`, 202 for notifications, event streams for the rest.
fn start_fake_server(requests: usize) -> (String, Seen, thread::JoinHandle<()>) {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/mcp", server.server_addr().to_ip().expect("ip"));
    let seen: Seen = Arc::default();
    let recorded = Arc::clone(&seen);
    let handle = thread::spawn(move || {
        for _ in 0..requests {
            let mut request = server.recv().expect("request");
            let mut body = String::new();
            request.as_reader().read_to_string(&mut body).expect("body");
            let authorization = find(&request, "authorization");
            let session = find(&request, "mcp-session-id");
            let message: Value = serde_json::from_str(&body).expect("json");
            let method = message["method"].as_str().unwrap_or_default().to_owned();
            recorded
                .lock()
                .expect("lock")
                .push((method.clone(), authorization, session));
            let id = message["id"].clone();
            let response = match method.as_str() {
                "initialize" => Response::from_string(
                    json!({ "jsonrpc": "2.0", "id": id, "result": { "protocolVersion": "2025-06-18" } }).to_string(),
                )
                .with_header(header("Content-Type", "application/json"))
                .with_header(header("Mcp-Session-Id", "session-1")),
                "notifications/initialized" => Response::from_string("").with_status_code(202),
                "tools/list" => {
                    let result = if message["params"]["cursor"].is_null() {
                        json!({ "tools": [{ "name": "one" }], "nextCursor": "next" })
                    } else {
                        json!({ "tools": [{ "name": "two" }] })
                    };
                    let event = json!({ "jsonrpc": "2.0", "id": id, "result": result });
                    Response::from_string(format!("event: message\ndata: {event}\n\n"))
                        .with_header(header("Content-Type", "text/event-stream"))
                }
                _ => Response::from_string(
                    json!({ "jsonrpc": "2.0", "id": id, "result": { "content": [{ "type": "text", "text": "done" }] } })
                        .to_string(),
                )
                .with_header(header("Content-Type", "application/json")),
            };
            request.respond(response).expect("respond");
        }
    });
    (url, seen, handle)
}

#[test]
fn opens_a_session_lists_every_page_and_calls_a_tool() {
    let (url, seen, handle) = start_fake_server(5);
    let mut client = UpstreamClient::open(&Client::new(), &url, "secret-token", Duration::from_secs(5)).expect("open");
    let tools = client.list_tools().expect("tools");
    let names: Vec<_> = tools.iter().map(|tool| tool["name"].as_str().expect("name")).collect();
    assert_eq!(names, ["one", "two"]);
    let result = client.call_tool("one", json!({})).expect("call");
    assert_eq!(result["content"][0]["text"], "done");
    handle.join().expect("fake server");

    let seen = seen.lock().expect("lock");
    assert!(
        seen.iter()
            .all(|(_, authorization, _)| authorization.as_deref() == Some("Bearer secret-token"))
    );
    assert_eq!(seen[0].2, None);
    assert!(
        seen[1..]
            .iter()
            .all(|(_, _, session)| session.as_deref() == Some("session-1"))
    );
}

#[test]
fn a_refused_token_is_reported_as_unauthorized() {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/mcp", server.server_addr().to_ip().expect("ip"));
    let handle = thread::spawn(move || {
        let request = server.recv().expect("request");
        request
            .respond(Response::from_string("").with_status_code(401))
            .expect("respond");
    });
    let error = UpstreamClient::open(&Client::new(), &url, "old", Duration::from_secs(5)).expect_err("refused");
    assert!(matches!(error, UpstreamError::Unauthorized));
    handle.join().expect("fake server");
}
