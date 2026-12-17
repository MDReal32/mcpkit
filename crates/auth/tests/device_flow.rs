use std::sync::{Arc, Mutex};
use std::thread;

use reqwest::blocking::Client;
use tiny_http::{Header, Response, Server};
use usemcpkit_auth::{
    AuthError, DeviceAuthorization, DeviceCode, DeviceTokenRequest, poll_device_token, request_device_code,
};

type Seen = Arc<Mutex<Vec<(String, String)>>>;

fn start_fake_server(answers: Vec<(&'static str, u16, String)>) -> (String, Seen, thread::JoinHandle<()>) {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
    let seen: Seen = Arc::default();
    let recorded = Arc::clone(&seen);
    let handle = thread::spawn(move || {
        for (path, status, body) in answers {
            let mut request = server.recv().expect("request");
            let mut text = String::new();
            request.as_reader().read_to_string(&mut text).expect("body");
            recorded.lock().expect("lock").push((request.url().to_owned(), text));
            assert_eq!(request.url(), path);
            let header = Header::from_bytes("Content-Type", "application/json").expect("header");
            request
                .respond(Response::from_string(body).with_status_code(status).with_header(header))
                .expect("respond");
        }
    });
    (base, seen, handle)
}

fn code() -> DeviceCode {
    DeviceCode {
        device_code: String::from("dev-1"),
        user_code: String::from("ABCD-1234"),
        verification_uri: String::from("https://example.org/device"),
        expires_in: 60,
        interval: 0,
    }
}

#[test]
fn asks_for_a_code_with_the_scopes() {
    let body = r#"{"device_code":"dev-1","user_code":"ABCD-1234","verification_uri":"https://example.org/device","expires_in":900,"interval":5}"#;
    let (base, seen, handle) = start_fake_server(vec![("/device", 200, String::from(body))]);
    let scopes = [String::from("read:user"), String::from("repo")];
    let authorization = DeviceAuthorization {
        endpoint: &format!("{base}/device"),
        client_id: "client-1",
        scopes: &scopes,
    };

    let device = request_device_code(&Client::new(), &authorization).expect("device code");
    handle.join().expect("fake server");

    assert_eq!(device.user_code, "ABCD-1234");
    assert_eq!(device.interval, 5);
    let seen = seen.lock().expect("lock");
    assert!(seen[0].1.contains("client_id=client-1"), "{}", seen[0].1);
    assert!(seen[0].1.contains("scope=read%3Auser+repo"), "{}", seen[0].1);
}

#[test]
fn a_missing_interval_defaults_to_five_seconds() {
    let body =
        r#"{"device_code":"d","user_code":"u","verification_uri":"https://example.org/device","expires_in":900}"#;
    let (base, _, handle) = start_fake_server(vec![("/device", 200, String::from(body))]);
    let authorization = DeviceAuthorization {
        endpoint: &format!("{base}/device"),
        client_id: "client-1",
        scopes: &[],
    };
    let device = request_device_code(&Client::new(), &authorization).expect("device code");
    handle.join().expect("fake server");
    assert_eq!(device.interval, 5);
}

#[test]
fn waits_while_pending_then_returns_the_token() {
    let pending = String::from(r#"{"error":"authorization_pending"}"#);
    let token = String::from(r#"{"access_token":"tok","token_type":"bearer","scope":"repo"}"#);
    let (base, seen, handle) = start_fake_server(vec![("/token", 200, pending), ("/token", 200, token)]);
    let device = code();
    let request = DeviceTokenRequest {
        token_endpoint: &format!("{base}/token"),
        client_id: "client-1",
        code: &device,
    };

    let stored = poll_device_token(&Client::new(), &request).expect("token");
    handle.join().expect("fake server");

    assert_eq!(stored.access_token, "tok");
    assert_eq!(stored.expires_at, None);
    assert_eq!(stored.refresh_token, None);
    let seen = seen.lock().expect("lock");
    assert_eq!(seen.len(), 2);
    assert!(seen[0].1.contains("device_code=dev-1"), "{}", seen[0].1);
    assert!(
        seen[0]
            .1
            .contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code"),
        "{}",
        seen[0].1
    );
    assert!(!seen[0].1.contains("client_secret"));
}

#[test]
fn reads_the_reason_from_a_400_answer_and_stops_on_a_refusal() {
    let denied = String::from(r#"{"error":"access_denied"}"#);
    let (base, _, handle) = start_fake_server(vec![("/token", 400, denied)]);
    let device = code();
    let request = DeviceTokenRequest {
        token_endpoint: &format!("{base}/token"),
        client_id: "client-1",
        code: &device,
    };
    let error = poll_device_token(&Client::new(), &request).expect_err("refused");
    handle.join().expect("fake server");
    assert!(matches!(error, AuthError::DeviceRejected(reason) if reason == "access_denied"));
}

#[test]
fn an_answer_that_is_not_json_names_the_status() {
    let (base, _, handle) = start_fake_server(vec![("/token", 502, String::from("bad gateway"))]);
    let device = code();
    let request = DeviceTokenRequest {
        token_endpoint: &format!("{base}/token"),
        client_id: "client-1",
        code: &device,
    };
    let error = poll_device_token(&Client::new(), &request).expect_err("failed");
    handle.join().expect("fake server");
    assert!(matches!(error, AuthError::Status { status: 502, .. }));
}
