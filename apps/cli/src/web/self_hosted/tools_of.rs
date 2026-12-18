use usemcpkit_manifest::SelfHostedProduct;

use super::consts::OPENAPI_TOOLS;

/// What serves the tools of a host: its published OpenAPI file from the product's first version with one, the local
/// program before it or when the version cannot be read.
pub fn tools_of(products: &[SelfHostedProduct], product: &str, version: &str) -> String {
    match products.iter().find(|candidate| candidate.name == product) {
        Some(product) if product.uses_openapi(version) == Some(true) => String::from(OPENAPI_TOOLS),
        Some(product) => format!("{} (local)", product.local_program.package),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use usemcpkit_manifest::LocalProgram;

    fn jira() -> SelfHostedProduct {
        SelfHostedProduct {
            name: String::from("jira"),
            title: String::from("Jira"),
            site_title: String::from("Jira Data Center"),
            version_path: String::from("/rest/applinks/1.0/manifest"),
            version_field: String::from("version"),
            user_path: String::from("/rest/api/2/myself"),
            user_field: String::from("name"),
            openapi_from: String::from("10.0"),
            local_program: LocalProgram {
                package: String::from("mcp-atlassian"),
                version: String::from("0.24.10"),
                executable: String::from("mcp-atlassian"),
                url_variable: String::from("JIRA_URL"),
                token_variable: String::from("JIRA_PERSONAL_TOKEN"),
            },
            token_page: String::from("/secure/ViewProfile.jspa"),
        }
    }

    #[test]
    fn picks_openapi_from_its_first_version() {
        assert_eq!(tools_of(&[jira()], "jira", "10.3.2"), "OpenAPI");
        assert_eq!(tools_of(&[jira()], "jira", "9.4.3"), "mcp-atlassian (local)");
        assert_eq!(tools_of(&[jira()], "jira", "nightly"), "mcp-atlassian (local)");
    }
}
