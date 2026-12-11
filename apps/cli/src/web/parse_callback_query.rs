use url::form_urlencoded;

use super::finish_connection::CallbackQuery;

/// Reads the query string of the redirect.
pub fn parse_callback_query(query: &str) -> CallbackQuery {
    let mut parsed = CallbackQuery::default();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let value = Some(value.into_owned());
        match key.as_ref() {
            "code" => parsed.code = value,
            "state" => parsed.state = value,
            "error" => parsed.error = value,
            "error_description" => parsed.error_description = value,
            "iss" => parsed.iss = value,
            _ => {}
        }
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_code_and_the_state() {
        let query = parse_callback_query("code=a%20b&state=s&iss=https%3A%2F%2Fi&other=1");
        assert_eq!(query.code.as_deref(), Some("a b"));
        assert_eq!(query.state.as_deref(), Some("s"));
        assert_eq!(query.iss.as_deref(), Some("https://i"));
        assert_eq!(query.error, None);
    }

    #[test]
    fn reads_an_error() {
        let query = parse_callback_query("error=access_denied&error_description=No&state=s");
        assert_eq!(query.error.as_deref(), Some("access_denied"));
        assert_eq!(query.error_description.as_deref(), Some("No"));
    }
}
