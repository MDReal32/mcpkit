use usemcpkit_manifest::SelfHostedProduct;

/// The product a site is added for: the one asked for, or the only one the server has.
pub fn pick_product<'a>(
    server: &str,
    products: &'a [SelfHostedProduct],
    asked: Option<&str>,
) -> Result<&'a SelfHostedProduct, String> {
    let names = || {
        products
            .iter()
            .map(|product| product.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (asked, products) {
        (Some(asked), _) => products
            .iter()
            .find(|product| product.name == asked)
            .ok_or_else(|| format!("{server} has no product \"{asked}\"; its products: {}", names())),
        (None, [only]) => Ok(only),
        (None, _) => Err(format!("{server} has several products; pass one of: {}", names())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use usemcpkit_manifest::TokenPage;

    fn product(name: &str) -> SelfHostedProduct {
        SelfHostedProduct {
            name: String::from(name),
            title: String::from(name),
            site_title: String::from(name),
            version_path: String::from("/version"),
            version_field: String::from("version"),
            user_path: String::from("/user"),
            user_field: String::from("name"),
            mcp_path: None,
            openapi_from: String::from("1.0"),
            local_program: None,
            token_pages: vec![TokenPage {
                title: String::from("Create a personal access token"),
                path: String::from("/tokens"),
                tip: None,
            }],
        }
    }

    #[test]
    fn picks_the_asked_or_the_only_product() {
        let one = [product("gitlab")];
        assert_eq!(
            pick_product("gitlab", &one, None).map(|found| &found.name),
            Ok(&String::from("gitlab"))
        );
        let two = [product("jira"), product("confluence")];
        assert_eq!(
            pick_product("rovo", &two, Some("confluence")).map(|found| &found.name),
            Ok(&String::from("confluence"))
        );
        assert!(pick_product("rovo", &two, None).is_err_and(|error| error.contains("jira, confluence")));
        assert!(pick_product("rovo", &two, Some("bitbucket")).is_err());
    }
}
