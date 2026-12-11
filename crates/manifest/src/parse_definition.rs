use crate::{Connect, ManifestError, ServerDefinition};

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
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Auth;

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
