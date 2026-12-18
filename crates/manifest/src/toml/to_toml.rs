use crate::check::check_definition;
use crate::{ManifestError, ServerDefinition};

/// Checks a server definition and writes it as the TOML the binary embeds.
pub fn to_toml(definition: &ServerDefinition) -> Result<String, ManifestError> {
    check_definition(definition)?;
    toml::to_string_pretty(definition).map_err(ManifestError::Write)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Auth, Connect, parse_definition};

    fn definition() -> ServerDefinition {
        ServerDefinition {
            name: String::from("github"),
            title: String::from("GitHub"),
            section: String::from("git"),
            connect: Connect::Remote {
                url: String::from("https://example.org/mcp"),
            },
            auth: Auth::DeviceFlow {
                client_id: String::from("abc"),
                device_authorization_endpoint: String::from("https://example.org/device"),
                token_endpoint: String::from("https://example.org/token"),
                scopes: vec![String::from("read:user")],
            },
            permissions: None,
            timeouts: None,
            self_hosted: None,
        }
    }

    #[test]
    fn writes_toml_that_reads_back_as_the_same_definition() {
        let text = to_toml(&definition()).expect("written");
        assert!(text.contains("client_id = \"abc\""), "{text}");
        assert_eq!(parse_definition(&text).expect("read"), definition());
    }

    #[test]
    fn refuses_a_definition_that_breaks_a_rule() {
        let mut wrong_name = definition();
        wrong_name.name = String::from("Git Hub");
        assert!(matches!(to_toml(&wrong_name), Err(ManifestError::InvalidName(_))));
        let mut wrong_section = definition();
        wrong_section.section = String::from("git/../x");
        assert!(matches!(to_toml(&wrong_section), Err(ManifestError::InvalidSection(_))));
        let mut wrong_url = definition();
        wrong_url.connect = Connect::Remote {
            url: String::from("nope"),
        };
        assert!(matches!(
            to_toml(&wrong_url),
            Err(ManifestError::InvalidUrl("connect.url"))
        ));
    }
}
