use std::error::Error;
use std::path::PathBuf;

use crate::consts::{CREDENTIALS_FILE, HOME_FOLDER, HOME_VARIABLE};

/// Where the credentials file lives: `USEMCPKIT_HOME`, or `.usemcpkit` in the user's home.
pub fn credentials_path() -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    if let Some(folder) = std::env::var_os(HOME_VARIABLE) {
        return Ok(PathBuf::from(folder).join(CREDENTIALS_FILE));
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("cannot find the home folder: set HOME or USEMCPKIT_HOME")?;
    Ok(PathBuf::from(home).join(HOME_FOLDER).join(CREDENTIALS_FILE))
}
