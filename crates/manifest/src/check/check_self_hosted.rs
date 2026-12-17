use std::collections::BTreeSet;

use super::is_valid_name::is_valid_name;
use crate::{ManifestError, SelfHostedProduct, version_numbers};

/// Checks the self-hosted products of a definition: valid unique names, no empty field, paths on the host and a
/// version to compare hosts with.
pub fn check_self_hosted(products: &[SelfHostedProduct]) -> Result<(), ManifestError> {
    let mut names = BTreeSet::new();
    for product in products {
        let required = [
            ("self_hosted.name", &product.name),
            ("self_hosted.title", &product.title),
            ("self_hosted.version_path", &product.version_path),
            ("self_hosted.version_field", &product.version_field),
            ("self_hosted.user_path", &product.user_path),
            ("self_hosted.user_field", &product.user_field),
            ("self_hosted.openapi_from", &product.openapi_from),
            ("self_hosted.local_program", &product.local_program),
            ("self_hosted.token_page", &product.token_page),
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
            ("self_hosted.version_path", &product.version_path),
            ("self_hosted.user_path", &product.user_path),
            ("self_hosted.token_page", &product.token_page),
        ];
        for (field, path) in paths {
            if !path.starts_with('/') {
                return Err(ManifestError::InvalidPath(field));
            }
        }
        if version_numbers(&product.openapi_from).is_none() {
            return Err(ManifestError::InvalidVersion("self_hosted.openapi_from"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(name: &str) -> SelfHostedProduct {
        SelfHostedProduct {
            name: String::from(name),
            title: String::from("Jira"),
            version_path: String::from("/rest/applinks/1.0/manifest"),
            version_field: String::from("version"),
            user_path: String::from("/rest/api/2/myself"),
            user_field: String::from("name"),
            openapi_from: String::from("10.0"),
            local_program: String::from("mcp-atlassian"),
            token_page: String::from("/secure/ViewProfile.jspa"),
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
        let mut no_version = product("jira");
        no_version.openapi_from = String::from("ten");
        assert!(matches!(
            check_self_hosted(&[no_version]),
            Err(ManifestError::InvalidVersion("self_hosted.openapi_from"))
        ));
        let mut empty = product("jira");
        empty.local_program = String::new();
        assert!(matches!(
            check_self_hosted(&[empty]),
            Err(ManifestError::EmptyField("self_hosted.local_program"))
        ));
    }
}
