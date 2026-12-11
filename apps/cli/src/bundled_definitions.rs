use usemcpkit_manifest::{ManifestError, ServerDefinition, parse_definition};

const BUNDLED: [&str; 1] = [include_str!("../../../servers/cloudflare.toml")];

/// The server definitions that ship inside the binary.
pub fn bundled_definitions() -> Result<Vec<ServerDefinition>, ManifestError> {
    BUNDLED.into_iter().map(parse_definition).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_definition_is_valid_and_unique() {
        let definitions = bundled_definitions().expect("bundled definitions");
        let mut names: Vec<_> = definitions.iter().map(|definition| definition.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), definitions.len());
    }
}
