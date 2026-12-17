use std::io;

use usemcpkit_auth::{DeviceAuthorization, request_device_code};
use usemcpkit_manifest::Auth;

use super::log_event::log_event;
use super::log_level::LogLevel;
use super::poll_in_background::poll_in_background;
use super::web_app::WebApp;
use super::web_error::WebError;

/// Starts a device sign-in: asks for the code, copies it to the clipboard and returns the page the user enters it on.
/// The token is saved by a background poll once the user approves. When the code cannot be copied the error carries it,
/// and the poll keeps running.
pub fn start_device_connection(
    app: &WebApp,
    name: &str,
    auth: &Auth,
    copy: &dyn Fn(&str) -> io::Result<()>,
) -> Result<String, WebError> {
    let Auth::DeviceFlow {
        client_id,
        device_authorization_endpoint,
        token_endpoint,
        scopes,
    } = auth
    else {
        return Err(WebError::UnsupportedAuth(auth.label()));
    };
    let code = request_device_code(
        &app.http,
        &DeviceAuthorization {
            endpoint: device_authorization_endpoint,
            client_id,
            scopes,
        },
    )?;
    let url = code.verification_uri.clone();
    let user_code = code.user_code.clone();
    poll_in_background(app, name, token_endpoint, client_id, code);
    log_event(LogLevel::Info, Some(name), "sign-in started");
    match copy(&user_code) {
        Ok(()) => Ok(url),
        Err(error) => Err(WebError::Clipboard {
            reason: error.to_string(),
            code: user_code,
            url,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::thread;
    use std::time::{Duration, Instant};

    use tiny_http::{Header, Response, Server};

    use super::*;
    use crate::web::test_app::test_app;

    fn fake_github() -> String {
        let server = Server::http("127.0.0.1:0").expect("bind");
        let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
        let origin = base.clone();
        thread::spawn(move || {
            for _ in 0..2 {
                let request = server.recv().expect("request");
                let answer = if request.url() == "/device" {
                    format!(
                        r#"{{"device_code":"dev","user_code":"ABCD-1234","verification_uri":"{origin}/page","expires_in":60,"interval":0}}"#
                    )
                } else {
                    String::from(r#"{"access_token":"tok","token_type":"bearer"}"#)
                };
                let header = Header::from_bytes("Content-Type", "application/json").expect("header");
                request
                    .respond(Response::from_string(answer).with_header(header))
                    .expect("respond");
            }
        });
        base
    }

    fn device_auth(base: &str) -> Auth {
        Auth::DeviceFlow {
            client_id: String::from("client-1"),
            device_authorization_endpoint: format!("{base}/device"),
            token_endpoint: format!("{base}/token"),
            scopes: vec![String::from("read:user")],
        }
    }

    fn wait_for_token(app: &WebApp) -> Option<String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(token) = app.store.token("github").expect("read") {
                return Some(token.access_token);
            }
            thread::sleep(Duration::from_millis(20));
        }
        None
    }

    #[test]
    fn copies_the_code_returns_the_page_and_saves_the_token_after_approval() {
        let (app, folder) = test_app("device");
        let base = fake_github();
        let copied = RefCell::new(Vec::new());
        let copy = |text: &str| {
            copied.borrow_mut().push(String::from(text));
            Ok(())
        };

        let url = start_device_connection(&app, "github", &device_auth(&base), &copy).expect("started");

        assert_eq!(url, format!("{base}/page"));
        assert_eq!(copied.into_inner(), vec![String::from("ABCD-1234")]);
        assert_eq!(wait_for_token(&app).as_deref(), Some("tok"));
        std::fs::remove_dir_all(folder).expect("clean up");
    }

    #[test]
    fn a_failed_copy_returns_the_code_and_the_sign_in_still_finishes() {
        let (app, folder) = test_app("device-no-clipboard");
        let base = fake_github();
        let copy = |_: &str| Err(io::Error::other("no clipboard"));

        let error = start_device_connection(&app, "github", &device_auth(&base), &copy).expect_err("not copied");

        match error {
            WebError::Clipboard { code, url, .. } => {
                assert_eq!(code, "ABCD-1234");
                assert_eq!(url, format!("{base}/page"));
            }
            other => panic!("unexpected error: {other}"),
        }
        assert_eq!(wait_for_token(&app).as_deref(), Some("tok"));
        std::fs::remove_dir_all(folder).expect("clean up");
    }

    #[test]
    fn refuses_an_auth_type_that_is_not_a_device_flow() {
        let (app, _) = test_app("device-wrong");
        let result = start_device_connection(&app, "cloudflare", &Auth::Dcr, &|_| Ok(()));
        assert!(matches!(result, Err(WebError::UnsupportedAuth(_))));
    }
}
