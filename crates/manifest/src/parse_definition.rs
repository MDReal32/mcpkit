use crate::{Auth, Connect, ManifestError, Permissions, ServerDefinition};

/// Parses and checks one server definition from TOML.
pub fn parse_definition(source: &str) -> Result<ServerDefinition, ManifestError> {
    let definition: ServerDefinition = toml::from_str(source).map_err(ManifestError::Invalid)?;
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
    }
    if let Some(Permissions::Url { url }) = &definition.permissions
        && url.trim().is_empty()
    {
        return Err(ManifestError::EmptyField("permissions.url"));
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
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
name = "cloudflare"
title = "Cloudflare"
section = "cloud"

[connect]
type = "remote"
url = "https://mcp.cloudflare.com/mcp"

[auth]
type = "dcr"
"#;

    const DEVICE_FLOW: &str = r#"type = "device_flow"
client_id = "abc"
device_authorization_endpoint = "https://example.org/device"
token_endpoint = "https://example.org/token"
scopes = ["read:user"]"#;

    #[test]
    fn parses_a_valid_definition() {
        let definition = parse_definition(VALID).expect("valid definition");
        assert_eq!(definition.name, "cloudflare");
        assert_eq!(definition.auth, Auth::Dcr);
        assert_eq!(
            definition.connect,
            Connect::Remote {
                url: String::from("https://mcp.cloudflare.com/mcp")
            }
        );
    }

    #[test]
    fn reads_a_device_flow_client() {
        let source = VALID.replace("type = \"dcr\"", DEVICE_FLOW);
        assert_eq!(
            parse_definition(&source).expect("valid").auth,
            Auth::DeviceFlow {
                client_id: String::from("abc"),
                device_authorization_endpoint: String::from("https://example.org/device"),
                token_endpoint: String::from("https://example.org/token"),
                scopes: vec![String::from("read:user")],
            }
        );
        let without_scopes = VALID.replace("type = \"dcr\"", &DEVICE_FLOW.replace("scopes = [\"read:user\"]", ""));
        assert!(matches!(
            parse_definition(&without_scopes).expect("valid").auth,
            Auth::DeviceFlow { scopes, .. } if scopes.is_empty()
        ));
    }

    #[test]
    fn rejects_a_device_flow_without_a_client_id() {
        let missing = VALID.replace("type = \"dcr\"", "type = \"device_flow\"");
        assert!(matches!(parse_definition(&missing), Err(ManifestError::Invalid(_))));
        let empty = VALID.replace("type = \"dcr\"", &DEVICE_FLOW.replace("\"abc\"", "\" \""));
        assert!(matches!(
            parse_definition(&empty),
            Err(ManifestError::EmptyField("auth.client_id"))
        ));
        let no_endpoint = VALID.replace("type = \"dcr\"", &DEVICE_FLOW.replace("https://example.org/token", ""));
        assert!(matches!(
            parse_definition(&no_endpoint),
            Err(ManifestError::EmptyField("auth.token_endpoint"))
        ));
    }

    #[test]
    fn reads_a_permissions_link() {
        let source = format!("{VALID}\n[permissions]\ntype = \"url\"\nurl = \"https://example.org/settings\"\n");
        assert_eq!(
            parse_definition(&source).expect("valid").permissions,
            Some(Permissions::Url {
                url: String::from("https://example.org/settings")
            })
        );
        assert_eq!(parse_definition(VALID).expect("valid").permissions, None);
    }

    #[test]
    fn rejects_an_empty_permissions_url_or_an_unknown_permissions_type() {
        let empty = format!("{VALID}\n[permissions]\ntype = \"url\"\nurl = \" \"\n");
        assert!(matches!(
            parse_definition(&empty),
            Err(ManifestError::EmptyField("permissions.url"))
        ));
        let unknown = format!("{VALID}\n[permissions]\ntype = \"modal\"\n");
        assert!(matches!(parse_definition(&unknown), Err(ManifestError::Invalid(_))));
    }

    #[test]
    fn a_definition_without_timeouts_has_none() {
        assert_eq!(parse_definition(VALID).expect("valid").timeouts, None);
    }

    #[test]
    fn reads_the_timeouts_of_a_service() {
        let source = format!("{VALID}\n[timeouts]\nsign_in_seconds = 300\nrequest_seconds = 90\n");
        let definition = parse_definition(&source).expect("valid");
        assert_eq!(definition.sign_in_seconds(), Some(300));
        assert_eq!(definition.request_seconds(), Some(90));
    }

    #[test]
    fn rejects_a_timeout_of_zero_or_an_unknown_timeout() {
        let zero = format!("{VALID}\n[timeouts]\nrequest_seconds = 0\n");
        assert!(matches!(
            parse_definition(&zero),
            Err(ManifestError::ZeroTimeout("timeouts.request_seconds"))
        ));
        let unknown = format!("{VALID}\n[timeouts]\nforever = 1\n");
        assert!(matches!(parse_definition(&unknown), Err(ManifestError::Invalid(_))));
    }

    #[test]
    fn a_definition_without_timeouts_writes_none() {
        let definition = parse_definition(VALID).expect("valid");
        let text = toml::to_string(&definition).expect("toml");
        assert!(!text.contains("timeouts"), "{text}");
    }

    #[test]
    fn rejects_an_empty_field() {
        let source = VALID.replace("\"Cloudflare\"", "\" \"");
        assert!(matches!(
            parse_definition(&source),
            Err(ManifestError::EmptyField("title"))
        ));
    }

    #[test]
    fn rejects_an_empty_url() {
        let source = VALID.replace("https://mcp.cloudflare.com/mcp", "");
        assert!(matches!(
            parse_definition(&source),
            Err(ManifestError::EmptyField("connect.url"))
        ));
    }

    #[test]
    fn rejects_an_unknown_field() {
        let source = format!("extra = 1\n{VALID}");
        assert!(matches!(parse_definition(&source), Err(ManifestError::Invalid(_))));
    }

    #[test]
    fn rejects_an_unknown_auth_or_connect_type() {
        for (from, to) in [("dcr", "token"), ("remote", "repo")] {
            let source = VALID.replace(from, to);
            assert!(
                matches!(parse_definition(&source), Err(ManifestError::Invalid(_))),
                "{to}"
            );
        }
    }
}
