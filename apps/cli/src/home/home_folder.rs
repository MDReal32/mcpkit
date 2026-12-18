use std::error::Error;
use std::path::PathBuf;

use super::consts::{HOME_FOLDER, HOME_VARIABLE};

/// The folder that keeps usemcpkit's files: `USEMCPKIT_HOME`, or `.usemcpkit` in the user's home.
pub fn home_folder() -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    if let Some(folder) = std::env::var_os(HOME_VARIABLE) {
        return Ok(PathBuf::from(folder));
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("cannot find the home folder: set HOME or USEMCPKIT_HOME")?;
    Ok(PathBuf::from(home).join(HOME_FOLDER))
}
