use std::path::{Path, PathBuf};

use usemcpkit_manifest::LocalProgram;

use super::program_folder::program_folder;

/// The command of an installed local program.
pub fn program_executable(runtime: &Path, program: &LocalProgram) -> PathBuf {
    let name = if cfg!(windows) {
        format!("{}.exe", program.executable)
    } else {
        program.executable.clone()
    };
    program_folder(runtime, program).join("bin").join(name)
}
