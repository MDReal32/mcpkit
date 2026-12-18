use include_dir::{Dir, File};

/// Every `.toml` file in an embedded folder and its subfolders, sorted by path.
pub fn embedded_toml_files(root: &'static Dir<'static>) -> Vec<&'static File<'static>> {
    let mut folders = vec![root];
    let mut files = Vec::new();
    while let Some(folder) = folders.pop() {
        folders.extend(folder.dirs());
        files.extend(
            folder
                .files()
                .filter(|file| file.path().extension().is_some_and(|extension| extension == "toml")),
        );
    }
    files.sort_by_key(|file| file.path());
    files
}
