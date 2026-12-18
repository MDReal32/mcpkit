use url::form_urlencoded::Serializer;

use super::consts::NEW_SITE_KEY;

/// The page's add form of a server for a form session, prefilled with a product, its host and, when given, the site
/// name.
pub fn add_site_url(
    origin: &str,
    server: &str,
    session: &str,
    product: &str,
    host: &str,
    name: Option<&str>,
) -> String {
    let mut query = Serializer::new(String::new());
    query.append_key_only(NEW_SITE_KEY);
    query.append_pair("session", session);
    if let Some(name) = name {
        query.append_pair("name", name);
    }
    query.append_pair("product", product);
    query.append_pair("host", host);
    format!("{origin}/#{server}?{}", query.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_prefilled_fields_in_the_hash() {
        assert_eq!(
            add_site_url(
                "http://127.0.0.1:4780",
                "gitlab",
                "s1",
                "gitlab",
                "git.company.com/x y",
                Some("company")
            ),
            "http://127.0.0.1:4780/#gitlab?new&session=s1&name=company&product=gitlab&host=git.company.com%2Fx+y"
        );
        assert_eq!(
            add_site_url("http://127.0.0.1:4780", "rovo", "s2", "jira", "jira.company.com", None),
            "http://127.0.0.1:4780/#rovo?new&session=s2&product=jira&host=jira.company.com"
        );
    }
}
