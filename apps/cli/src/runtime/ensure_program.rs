use std::fs;
use std::path::{Path, PathBuf};

use reqwest::blocking::Client;
use usemcpkit_manifest::LocalProgram;

use super::install_program::install_program;
use super::install_uv::install_uv;
use super::program_executable::program_executable;
use super::runtime_error::RuntimeError;

/// The command of a local program, installed first when it is not there. `before_install` runs only then, so the user
/// can be told why this call is slow.
pub fn ensure_program(
    http: &Client,
    runtime: &Path,
    program: &LocalProgram,
    before_install: impl FnOnce(),
) -> Result<PathBuf, RuntimeError> {
    let executable = program_executable(runtime, program);
    if executable.is_file() {
        return Ok(executable);
    }
    before_install();
    fs::create_dir_all(runtime)?;
    let uv = install_uv(http, runtime)?;
    install_program(&uv, runtime, program)?;
    if !executable.is_file() {
        return Err(RuntimeError::Install(format!(
            "{} installed no command named {}",
            program.package, program.executable
        )));
    }
    Ok(executable)
}
