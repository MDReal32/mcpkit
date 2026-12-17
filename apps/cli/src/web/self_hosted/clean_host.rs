use crate::web::WebError;

/// The host as it is stored: without `https://` and a trailing `/`, with its context path when it has one. A host
/// reached over plain HTTP keeps its `http://`.
pub fn clean_host(host: &str) -> Result<String, WebError> {
    let host = host.trim();
    let (scheme, address) = match host.strip_prefix("http://") {
        Some(address) => ("http://", address),
        None => ("", host.strip_prefix("https://").unwrap_or(host)),
    };
    let address = address.trim_end_matches('/');
    if address.is_empty()
        || address.contains("://")
        || address.contains(char::is_whitespace)
        || address.starts_with('/')
    {
        return Err(WebError::BadRequest(format!(
            "{host} is not a host such as jira.company.com"
        )));
    }
    Ok(format!("{scheme}{address}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_host_and_its_context_path() {
        assert_eq!(
            clean_host(" https://jira.cybernet.az/ ").expect("host"),
            "jira.cybernet.az"
        );
        assert_eq!(clean_host("example.org/jira").expect("host"), "example.org/jira");
        assert_eq!(
            clean_host("http://10.0.0.5:8080/").expect("host"),
            "http://10.0.0.5:8080"
        );
    }

    #[test]
    fn refuses_what_is_not_a_host() {
        for host in [
            "",
            "https://",
            "http://",
            "ftp://jira.example.org",
            "jira example.org",
            "/jira",
        ] {
            assert!(clean_host(host).is_err(), "{host}");
        }
    }
}
