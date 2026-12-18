use std::collections::BTreeSet;

use super::check_local_program::check_local_program;
use super::check_token_pages::check_token_pages;
use super::is_valid_name::is_valid_name;
use crate::{ManifestError, SelfHostedProduct, version_numbers};

/// Checks the self-hosted products of a definition: valid unique names, no empty field, paths on the host, a version to
/// compare hosts with and a valid local program.
pub fn check_self_hosted(products: &[SelfHostedProduct]) -> Result<(), ManifestError> {
    let mut names = BTreeSet::new();
    for product in products {
        let required = [
            ("self_hosted.name", &product.name),
            ("self_hosted.title", &product.title),
            ("self_hosted.site_title", &product.site_title),
            ("self_hosted.version_path", &product.version_path),
            ("self_hosted.version_field", &product.version_field),
            ("self_hosted.user_path", &product.user_path),
            ("self_hosted.user_field", &product.user_field),
            ("self_hosted.openapi_from", &product.openapi_from),
        ];
        for (field, value) in required {
            if value.trim().is_empty() {
                return Err(ManifestError::EmptyField(field));
            }
        }
        if !is_valid_name(&product.name) {
            return Err(ManifestError::InvalidName(product.name.clone()));
        }
        if !names.insert(product.name.as_str()) {
            return Err(ManifestError::DuplicateProduct(product.name.clone()));
        }
        let paths = [
            ("self_hosted.version_path", Some(&product.version_path)),
            ("self_hosted.user_path", Some(&product.user_path)),
            ("self_hosted.mcp_path", product.mcp_path.as_ref()),
        ];
        for (field, path) in paths.into_iter().filter_map(|(field, path)| Some((field, path?))) {
            if !path.starts_with('/') {
                return Err(ManifestError::InvalidPath(field));
            }
        }
        if version_numbers(&product.openapi_from).is_none() {
            return Err(ManifestError::InvalidVersion("self_hosted.openapi_from"));
        }
        check_token_pages(&product.token_pages)?;
        if let Some(program) = &product.local_program {
            check_local_program(program)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocalProgram, TokenPage};

    fn product(name: &str) -> SelfHostedProduct {
        SelfHostedProduct {
            name: String::from(name),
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
    fn accepts_valid_products() {
        assert!(check_self_hosted(&[product("jira"), product("confluence")]).is_ok());
    }

    #[test]
    fn refuses_a_product_that_breaks_a_rule() {
        assert!(matches!(
            check_self_hosted(&[product("jira"), product("jira")]),
            Err(ManifestError::DuplicateProduct(_))
        ));
        assert!(matches!(
            check_self_hosted(&[product("Jira")]),
            Err(ManifestError::InvalidName(_))
        ));
        let mut relative = product("jira");
        relative.user_path = String::from("rest/api/2/myself");
        assert!(matches!(
            check_self_hosted(&[relative]),
            Err(ManifestError::InvalidPath("self_hosted.user_path"))
        ));
        let mut relative_mcp = product("jira");
        relative_mcp.mcp_path = Some(String::from("api/v4/mcp"));
        assert!(matches!(
            check_self_hosted(&[relative_mcp]),
            Err(ManifestError::InvalidPath("self_hosted.mcp_path"))
        ));
        let mut no_version = product("jira");
        no_version.openapi_from = String::from("ten");
        assert!(matches!(
            check_self_hosted(&[no_version]),
            Err(ManifestError::InvalidVersion("self_hosted.openapi_from"))
        ));
        let mut empty = product("jira");
        empty.site_title = String::new();
        assert!(matches!(
            check_self_hosted(&[empty]),
            Err(ManifestError::EmptyField("self_hosted.site_title"))
        ));
    }
}
