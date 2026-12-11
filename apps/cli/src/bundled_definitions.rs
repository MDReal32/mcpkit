use std::error::Error;

use include_dir::{Dir, include_dir};
use usemcpkit_manifest::{ServerDefinition, parse_definition};

static BUNDLED: Dir = include_dir!("$CARGO_MANIFEST_DIR/../servers/build");

/// The server definitions that ship inside the binary: every `.toml` file the servers build produced.
pub fn bundled_definitions() -> Result<Vec<ServerDefinition>, Box<dyn Error + Send + Sync>> {
    let mut files: Vec<_> = BUNDLED
        .files()
        .filter(|file| file.path().extension().is_some_and(|extension| extension == "toml"))
        .collect();
    files.sort_by_key(|file| file.path());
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
    fn each_file_is_named_after_its_server() {
        for file in BUNDLED.files() {
            let definition = parse_definition(file.contents_utf8().expect("utf-8")).expect("definition");
            let stem = file.path().file_stem().and_then(|stem| stem.to_str());
            assert_eq!(stem, Some(definition.name.as_str()));
        }
    }
}
