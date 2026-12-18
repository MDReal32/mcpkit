use super::check_self_hosted::check_self_hosted;
use super::check_url::check_url;
use super::is_valid_name::is_valid_name;
use super::is_valid_section::is_valid_section;
use crate::{Auth, Connect, ManifestError, Permissions, ServerDefinition};

/// Checks the rules every server definition follows, whether it was read from TOML or written in TypeScript.
pub fn check_definition(definition: &ServerDefinition) -> Result<(), ManifestError> {
    let Connect::Remote { url } = &definition.connect;
    let required = [
        ("name", &definition.name),
        ("title", &definition.title),
        ("section", &definition.section),
        ("connect.url", url),
    ];
    for (field, value) in required {
        if value.trim().is_empty() {
            return Err(ManifestError::EmptyField(field));
        }
    }
    if !is_valid_name(&definition.name) {
        return Err(ManifestError::InvalidName(definition.name.clone()));
    }
    if !is_valid_section(&definition.section) {
        return Err(ManifestError::InvalidSection(definition.section.clone()));
    }
    check_url("connect.url", url)?;
    if let Auth::OauthApp { client_id } = &definition.auth
        && client_id.trim().is_empty()
    {
        return Err(ManifestError::EmptyField("auth.client_id"));
    }
    if let Auth::DeviceFlow {
        client_id,
        device_authorization_endpoint,
        token_endpoint,
        ..
    } = &definition.auth
    {
        let device_fields = [
            ("auth.client_id", client_id),
            ("auth.device_authorization_endpoint", device_authorization_endpoint),
            ("auth.token_endpoint", token_endpoint),
        ];
        for (field, value) in device_fields {
            if value.trim().is_empty() {
                return Err(ManifestError::EmptyField(field));
            }
        }
        check_url("auth.device_authorization_endpoint", device_authorization_endpoint)?;
        check_url("auth.token_endpoint", token_endpoint)?;
    }
    if let Some(Permissions::Url { url }) = &definition.permissions {
        if url.trim().is_empty() {
            return Err(ManifestError::EmptyField("permissions.url"));
        }
        check_url("permissions.url", url)?;
    }
    if let Some(products) = &definition.self_hosted {
        check_self_hosted(products)?;
    }
    let timeouts = [
        ("timeouts.sign_in_seconds", definition.sign_in_seconds()),
        ("timeouts.request_seconds", definition.request_seconds()),
    ];
    for (field, value) in timeouts {
        if value == Some(0) {
            return Err(ManifestError::ZeroTimeout(field));
        }
    }
    Ok(())
}
