use std::path::Path;
use std::process::Command;

use super::consts::{CACHE_FOLDER, PYTHON_FOLDER};

/// A command for usemcpkit's own uv that keeps everything in the runtime folder: no configuration file of the user, no
/// `UV_` variable of the user, and only Python versions that uv installs there.
pub fn uv_command(uv: &Path, runtime: &Path) -> Command {
    let mut command = Command::new(uv);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("UV_") || name == "VIRTUAL_ENV" {
            command.env_remove(name);
        }
    }
    let python = runtime.join(PYTHON_FOLDER);
    command
        .env("UV_NO_CONFIG", "1")
        .env("UV_NO_PROGRESS", "1")
        .env("UV_CACHE_DIR", runtime.join(CACHE_FOLDER))
        .env("UV_PYTHON_INSTALL_DIR", &python)
        .env("UV_PYTHON_BIN_DIR", python.join("bin"))
        .env("UV_PYTHON_PREFERENCE", "only-managed")
        .env("UV_PYTHON_DOWNLOADS", "automatic");
    command
}
