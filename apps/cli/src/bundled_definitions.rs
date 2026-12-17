use std::error::Error;

use include_dir::{Dir, include_dir};
use usemcpkit_manifest::{ServerDefinition, parse_definition};

use crate::embedded_toml_files::embedded_toml_files;

static BUNDLED: Dir = include_dir!("$CARGO_MANIFEST_DIR/../servers/build");

/// The server definitions that ship inside the binary: every `.toml` file the servers build produced, one folder per
/// section.
pub fn bundled_definitions() -> Result<Vec<ServerDefinition>, Box<dyn Error + Send + Sync>> {
    let files = embedded_toml_files(&BUNDLED);
    let mut definitions = Vec::with_capacity(files.len());
    for file in files {
        let path = file.path().display();
        let source = file
            .contents_utf8()
            .ok_or_else(|| format!("{path} is not valid UTF-8"))?;
        definitions.push(parse_definition(source).map_err(|error| format!("{path}: {error}"))?);
    }
    Ok(definitions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_definition_is_valid_and_unique() {
        let definitions = bundled_definitions().expect("bundled definitions");
        assert!(definitions.iter().any(|definition| definition.name == "cloudflare"));
        let mut names: Vec<_> = definitions.iter().map(|definition| definition.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), definitions.len());
    }

    #[test]
    fn each_file_is_named_after_its_server_in_the_folder_of_its_section() {
        let files = embedded_toml_files(&BUNDLED);
        assert!(!files.is_empty());
        for file in files {
            let definition = parse_definition(file.contents_utf8().expect("utf-8")).expect("definition");
            let stem = file.path().file_stem().and_then(|stem| stem.to_str());
            let folder = file
                .path()
                .parent()
                .and_then(|parent| parent.file_name())
                .and_then(|name| name.to_str());
            assert_eq!(stem, Some(definition.name.as_str()));
            assert_eq!(folder, Some(definition.section.as_str()));
        }
    }
}
