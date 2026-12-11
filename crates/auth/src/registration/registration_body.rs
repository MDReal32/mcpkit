use serde_json::{Value, json};

use super::consts::CLIENT_NAME;
use crate::ClientDetails;

/// The body of a dynamic client registration request: a public client for one redirect uri, with the details that are set.
pub fn registration_body(redirect_uri: &str, details: Option<&ClientDetails>) -> Value {
    let mut body = json!({
        "client_name": CLIENT_NAME,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    let Some(details) = details else {
        return body;
    };
    let optional = [
        ("client_uri", &details.client_uri),
        ("logo_uri", &details.logo_uri),
        ("tos_uri", &details.tos_uri),
        ("policy_uri", &details.policy_uri),
    ];
    if let Value::Object(fields) = &mut body {
        for (key, value) in optional {
            if let Some(value) = value {
                fields.insert(String::from(key), Value::String(value.clone()));
            }
        }
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_only_the_details_that_are_set() {
        let details = ClientDetails {
            client_uri: Some(String::from("https://example.org/app")),
            ..ClientDetails::default()
        };
        let body = registration_body("http://127.0.0.1:1/callback", Some(&details));
        assert_eq!(body["client_uri"], "https://example.org/app");
        assert_eq!(body["client_name"], "UseMCPKit");
        for absent in ["logo_uri", "tos_uri", "policy_uri"] {
            assert!(body.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn a_public_client_with_the_redirect_uri() {
        let body = registration_body("http://127.0.0.1:1/callback", None);
        assert_eq!(body["redirect_uris"][0], "http://127.0.0.1:1/callback");
        assert_eq!(body["token_endpoint_auth_method"], "none");
        assert!(body.get("client_uri").is_none());
    }
}
