use super::pending_connection::PendingConnection;
use super::web_error::WebError;

/// Checks the `iss` of a redirect against the issuer the sign-in was started with (RFC 9207).
/// A redirect without `iss` passes unless the server promised to send it.
pub fn check_issuer(pending: &PendingConnection, iss: Option<&str>) -> Result<(), WebError> {
    match iss {
        Some(iss) if iss == pending.issuer => Ok(()),
        Some(_) => Err(WebError::IssuerMismatch),
        None if pending.iss_required => Err(WebError::MissingIssuer),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(iss_required: bool) -> PendingConnection {
        PendingConnection {
            server: String::from("cloudflare"),
            token_endpoint: String::from("https://issuer/token"),
            client_id: String::from("c"),
            redirect_uri: String::from("http://127.0.0.1:4780/callback/cloudflare"),
            issuer: String::from("https://issuer"),
            iss_required,
            verifier: String::from("v"),
            resource: String::from("https://issuer/mcp"),
        }
    }

    #[test]
    fn accepts_the_same_issuer() {
        assert!(check_issuer(&pending(true), Some("https://issuer")).is_ok());
    }

    #[test]
    fn refuses_another_issuer_even_when_not_required() {
        assert!(matches!(
            check_issuer(&pending(false), Some("https://evil")),
            Err(WebError::IssuerMismatch)
        ));
    }

    #[test]
    fn a_missing_issuer_passes_only_when_it_was_not_promised() {
        assert!(check_issuer(&pending(false), None).is_ok());
        assert!(matches!(
            check_issuer(&pending(true), None),
            Err(WebError::MissingIssuer)
        ));
    }
}
