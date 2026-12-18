use std::path::Path;
use std::process::Command;

use super::consts::KEPT_VARIABLES;

/// A command that runs an installed local program with only the kept variables of the user's environment and the
/// given ones. It runs in the runtime folder, so a `.env` file where the user started usemcpkit is not read.
pub fn program_command(executable: &Path, runtime: &Path, variables: &[(&str, &str)]) -> Command {
    let mut command = Command::new(executable);
    command.env_clear().current_dir(runtime);
    for &name in KEPT_VARIABLES {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command.envs(variables.iter().copied());
    command
}
