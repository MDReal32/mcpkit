use std::fs;
use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;

use super::runtime_error::RuntimeError;

/// Writes the `uv` program from a release archive (`.tar.gz`) to a path, executable. It is written next to the path
/// first and moved there at the end, so a half-written uv is never used.
pub fn unpack_uv(archive: &[u8], target: &Path) -> Result<(), RuntimeError> {
    let mut entries = tar::Archive::new(GzDecoder::new(archive));
    for entry in entries.entries()? {
        let mut entry = entry?;
        if entry.path()?.file_name().and_then(|name| name.to_str()) != Some("uv") {
            continue;
        }
        let mut program = Vec::new();
        entry.read_to_end(&mut program)?;
        let partial = target.with_extension("partial");
        fs::write(&partial, program)?;
        make_executable(&partial)?;
        fs::rename(&partial, target)?;
        return Ok(());
    }
    Err(RuntimeError::Install(String::from("the uv archive has no uv program")))
}

#[cfg(unix)]
fn make_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;

    fn archive_with(path: &str, content: &[u8]) -> Vec<u8> {
        let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder.append_data(&mut header, path, content).expect("append");
        builder.into_inner().expect("tar").finish().expect("gzip")
    }

    #[test]
    fn writes_uv_from_the_archive() {
        let folder = std::env::temp_dir().join(format!("usemcpkit-unpack-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        let target = folder.join("uv");
        unpack_uv(&archive_with("uv-aarch64-apple-darwin/uv", b"program"), &target).expect("unpack");
        assert_eq!(fs::read(&target).expect("read"), b"program");
        assert!(matches!(
            unpack_uv(
                &archive_with("uv-aarch64-apple-darwin/uvx", b"other"),
                &folder.join("none")
            ),
            Err(RuntimeError::Install(_))
        ));
        fs::remove_dir_all(&folder).expect("clean");
    }
}
