use std::error::Error;
use std::path::PathBuf;

use super::consts::RUNTIME_FOLDER;
use super::home_folder::home_folder;

/// Where usemcpkit keeps its own uv and the local programs it installs, in the home folder.
pub fn runtime_folder() -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    Ok(home_folder()?.join(RUNTIME_FOLDER))
}
