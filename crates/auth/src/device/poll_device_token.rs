use std::thread;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;

use super::consts::{DEVICE_GRANT_TYPE, SLOW_DOWN_SECONDS};
use super::device_token_answer::DeviceTokenAnswer;
use super::device_token_request::DeviceTokenRequest;
use crate::{AuthError, StoredToken, unix_now};

/// Polls the token endpoint until the user approves, refuses, or the code expires (RFC 8628, section 3.5).
pub fn poll_device_token(http: &Client, request: &DeviceTokenRequest) -> Result<StoredToken, AuthError> {
    let deadline = Instant::now() + Duration::from_secs(request.code.expires_in);
    let mut interval = request.code.interval;
    loop {
        thread::sleep(Duration::from_secs(interval));
        if Instant::now() >= deadline {
            return Err(AuthError::DeviceRejected(String::from("expired_token")));
        }
        let answer = ask(http, request)?;
        if let Some(access_token) = answer.access_token {
            return Ok(StoredToken {
                access_token,
                token_type: answer.token_type.unwrap_or_else(|| String::from("Bearer")),
                refresh_token: answer.refresh_token,
                expires_at: answer.expires_in.map(|seconds| unix_now() + seconds),
                scope: answer.scope,
                client_id: Some(String::from(request.client_id)),
            });
        }
        match answer.error.as_deref() {
            Some("authorization_pending") => {}
            Some("slow_down") => interval += SLOW_DOWN_SECONDS,
            Some(reason) => return Err(AuthError::DeviceRejected(String::from(reason))),
            None => {
                return Err(AuthError::Invalid(String::from(
                    "the token endpoint gave neither a token nor an error",
                )));
            }
        }
    }
}

fn ask(http: &Client, request: &DeviceTokenRequest) -> Result<DeviceTokenAnswer, AuthError> {
    let form = [
        ("grant_type", DEVICE_GRANT_TYPE),
        ("device_code", request.code.device_code.as_str()),
        ("client_id", request.client_id),
    ];
    let response = http
        .post(request.token_endpoint)
        .header("Accept", "application/json")
        .form(&form)
        .send()?;
    let status = response.status();
    let body = response.text()?;
    serde_json::from_str(&body).map_err(|error| {
        if status.is_success() {
            AuthError::Invalid(format!("the token endpoint gave an answer that is not JSON: {error}"))
        } else {
            AuthError::Status {
                url: String::from(request.token_endpoint),
                status: status.as_u16(),
            }
        }
    })
}
