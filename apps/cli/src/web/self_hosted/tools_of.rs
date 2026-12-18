use usemcpkit_manifest::SelfHostedProduct;

use super::consts::{MCP_TOOLS, OPENAPI_TOOLS};

/// What serves the tools of a host: its own MCP server when that answered its token, its published OpenAPI file from
/// the product's first version with one, the local program before it or when the version cannot be read.
pub fn tools_of(products: &[SelfHostedProduct], product: &str, version: &str, mcp: bool) -> String {
    let Some(product) = products.iter().find(|candidate| candidate.name == product) else {
        return String::new();
    };
    if mcp {
        return String::from(MCP_TOOLS);
    }
    match &product.local_program {
        Some(program) if product.uses_openapi(version) != Some(true) => format!("{} (local)", program.package),
        _ => String::from(OPENAPI_TOOLS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use usemcpkit_manifest::{LocalProgram, TokenPage};

    fn jira() -> SelfHostedProduct {
        SelfHostedProduct {
            name: String::from("jira"),
            title: String::from("Jira"),
            site_title: String::from("Jira Data Center"),
            version_path: String::from("/rest/applinks/1.0/manifest"),
            version_field: String::from("version"),
            user_path: String::from("/rest/api/2/myself"),
            user_field: String::from("name"),
            mcp_path: None,
            openapi_from: String::from("10.0"),
            local_program: Some(LocalProgram {
                package: String::from("mcp-atlassian"),
                version: String::from("0.24.10"),
                executable: String::from("mcp-atlassian"),
                url_variable: String::from("JIRA_URL"),
                token_variable: String::from("JIRA_PERSONAL_TOKEN"),
            }),
            token_pages: vec![TokenPage {
                title: String::from("Create a personal access token"),
                path: String::from("/secure/ViewProfile.jspa"),
                tip: None,
            }],
        }
    }

    #[test]
    fn picks_openapi_from_its_first_version() {
        assert_eq!(tools_of(&[jira()], "jira", "10.3.2", false), "OpenAPI");
        assert_eq!(tools_of(&[jira()], "jira", "9.4.3", false), "mcp-atlassian (local)");
        assert_eq!(tools_of(&[jira()], "jira", "nightly", false), "mcp-atlassian (local)");
    }

    #[test]
    fn prefers_the_hosts_own_mcp_server() {
        assert_eq!(tools_of(&[jira()], "jira", "9.4.3", true), "MCP");
        let mut without_program = jira();
        without_program.local_program = None;
        assert_eq!(tools_of(&[without_program], "jira", "9.4.3", false), "OpenAPI");
    }
}
