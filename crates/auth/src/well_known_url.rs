use url::Url;

use crate::AuthError;

/// The well-known url of a resource or issuer (RFC 8414, RFC 9728): the suffix goes between the host and the path.
pub fn well_known_url(base: &str, suffix: &str) -> Result<String, AuthError> {
    let mut url = Url::parse(base).map_err(|error| AuthError::Invalid(format!("{base} is not a url: {error}")))?;
    let path = url.path().trim_end_matches('/').to_owned();
    url.set_path(&format!("/.well-known/{suffix}{path}"));
    url.set_query(None);
    url.set_fragment(None);
    Ok(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_suffix_before_the_path() {
        let url = well_known_url("https://mcp.cloudflare.com/mcp", "oauth-protected-resource").expect("url");
        assert_eq!(
            url,
            "https://mcp.cloudflare.com/.well-known/oauth-protected-resource/mcp"
        );
    }

    #[test]
    fn works_without_a_path() {
        let url = well_known_url("https://mcp.cloudflare.com", "oauth-authorization-server").expect("url");
        assert_eq!(url, "https://mcp.cloudflare.com/.well-known/oauth-authorization-server");
    }

    #[test]
    fn rejects_something_that_is_not_a_url() {
        assert!(well_known_url("not a url", "x").is_err());
    }
}
