use std::path::Path;

use usemcpkit_manifest::LocalProgram;

use super::program_folder::program_folder;
use super::runtime_error::RuntimeError;
use super::uv_command::uv_command;

/// The most characters of uv's output an install error keeps.
const OUTPUT_LIMIT: usize = 600;

/// Installs the pinned version of a local program into its own folder with usemcpkit's uv.
pub fn install_program(uv: &Path, runtime: &Path, program: &LocalProgram) -> Result<(), RuntimeError> {
    let folder = program_folder(runtime, program);
    let output = uv_command(uv, runtime)
        .env("UV_TOOL_DIR", folder.join("tools"))
        .env("UV_TOOL_BIN_DIR", folder.join("bin"))
        .args(["tool", "install", "--quiet"])
        .arg(format!("{}=={}", program.package, program.version))
        .current_dir(runtime)
        .output()?;
    if output.status.success() {
        return Ok(());
    }
    let written = String::from_utf8_lossy(&output.stderr);
    let start = written
        .char_indices()
        .rev()
        .nth(OUTPUT_LIMIT)
        .map_or(0, |(index, _)| index);
    Err(RuntimeError::Install(written[start..].trim().to_owned()))
}
