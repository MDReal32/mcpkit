use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::AuthError;

/// Writes a file that only its owner can read, by writing a sibling file and renaming it.
pub fn write_private(path: &Path, content: &str) -> Result<(), AuthError> {
    let temporary = path.with_extension("toml.tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&temporary, path)?;
    Ok(())
}
