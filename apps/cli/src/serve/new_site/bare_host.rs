/// A host as typed, compared without its scheme, case and trailing `/`.
pub fn bare_host(host: &str) -> String {
    let host = host.trim();
    let host = host
        .strip_prefix("https://")
        .or_else(|| host.strip_prefix("http://"))
        .unwrap_or(host);
    host.trim_end_matches('/').to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_the_scheme_case_and_trailing_slash() {
        assert_eq!(bare_host(" https://Git.Company.com/ "), "git.company.com");
        assert_eq!(bare_host("http://example.org/jira"), "example.org/jira");
    }
}
