use url::form_urlencoded;

use crate::web::WebError;

/// Where the page opens after a sign-in: the server's own page (`/#rovo`) when the server is known, with the error in
/// the query when the sign-in failed.
pub fn callback_location(result: &Result<(), WebError>, server: Option<&str>) -> String {
    let query = match result {
        Ok(()) => String::new(),
        Err(error) => format!(
            "?error={}",
            form_urlencoded::byte_serialize(error.to_string().as_bytes()).collect::<String>()
        ),
    };
    let fragment = server.map(|name| format!("#{name}")).unwrap_or_default();
    format!("/{query}{fragment}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_page_of_the_server() {
        assert_eq!(callback_location(&Ok(()), Some("rovo")), "/#rovo");
        assert_eq!(callback_location(&Ok(()), None), "/");
        let failed = callback_location(&Err(WebError::MissingParameter("code")), Some("rovo"));
        assert!(failed.starts_with("/?error=the+redirect+has+no+code"));
        assert!(failed.ends_with("#rovo"));
    }
}
