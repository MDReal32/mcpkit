use serde::{Deserialize, Serialize};

use crate::{LocalProgram, TokenPage, version_numbers};

/// A product of the service that users also run on their own host (Atlassian Data Center, GitLab Self-Managed), signed
/// in with a personal access token. Paths are on the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "napi", napi_derive::napi(object))]
pub struct SelfHostedProduct {
    /// Stable id, the first part of the server name of a site (`jira/cybernet`).
    pub name: String,
    /// Name shown to the user.
    pub title: String,
    /// The title of a site of this product in `search` and `execute` (`Jira Data Center`).
    pub site_title: String,
    /// The path that answers the version as JSON. It is asked with the token, which hosts that need none ignore.
    pub version_path: String,
    /// The field of that answer that holds the version.
    pub version_field: String,
    /// The path that answers the signed-in user as JSON.
    pub user_path: String,
    /// The field that answer has only when the token is accepted.
    pub user_field: String,
    /// The path where the host serves MCP itself. A host whose MCP server answers the token gets its tools there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_path: Option<String>,
    /// The first version whose tools come from its published OpenAPI file. Older hosts run the local program.
    pub openapi_from: String,
    /// The local program that serves the tools of older hosts. Without one, older hosts cannot be added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_program: Option<LocalProgram>,
    /// The pages where the user creates a personal access token, one for each kind of token the host takes.
    pub token_pages: Vec<TokenPage>,
}

impl SelfHostedProduct {
    /// Whether a host of this version gets its tools from the published OpenAPI file, or `None` when the version cannot
    /// be read.
    pub fn uses_openapi(&self, version: &str) -> Option<bool> {
        Some(version_numbers(version)? >= version_numbers(&self.openapi_from)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn older_versions_run_the_local_program() {
        assert_eq!(jira().uses_openapi("9.4.3"), Some(false));
        assert_eq!(jira().uses_openapi("10.0"), Some(true));
        assert_eq!(jira().uses_openapi("11.3.1"), Some(true));
        assert_eq!(jira().uses_openapi("unknown"), None);
    }
}
