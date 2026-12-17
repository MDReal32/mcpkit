/// The server a request path is about, for the log.
pub fn request_server(path: &str) -> Option<&str> {
    path.strip_prefix("/api/servers/")?.strip_suffix("/connect")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_server_of_a_connect() {
        assert_eq!(request_server("/api/servers/cloudflare/connect"), Some("cloudflare"));
    }

    #[test]
    fn other_paths_have_no_server() {
        assert_eq!(request_server("/"), None);
        assert_eq!(request_server("/callback"), None);
        assert_eq!(request_server("/api/servers"), None);
    }
}
