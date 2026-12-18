/// The url of a path on a stored host: over HTTPS unless the host keeps an `http://`.
pub fn host_url(host: &str, path: &str) -> String {
    if host.starts_with("http://") {
        return format!("{host}{path}");
    }
    format!("https://{host}{path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_https_unless_the_host_says_http() {
        assert_eq!(
            host_url("jira.cybernet.az", "/rest/api/2/myself"),
            "https://jira.cybernet.az/rest/api/2/myself"
        );
        assert_eq!(
            host_url("http://10.0.0.5:8080", "/status"),
            "http://10.0.0.5:8080/status"
        );
    }
}
