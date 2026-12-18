use std::path::{Path, PathBuf};

use usemcpkit_manifest::LocalProgram;

use super::consts::PROGRAMS_FOLDER;

/// The folder of one version of a local program, with its own tools and `bin` folders, so versions never replace each
/// other and an installed version is known by its command being there.
pub fn program_folder(runtime: &Path, program: &LocalProgram) -> PathBuf {
    runtime
        .join(PROGRAMS_FOLDER)
        .join(&program.package)
        .join(&program.version)
}
