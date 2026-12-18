use std::error::Error;
use std::path::PathBuf;

use super::consts::CREDENTIALS_FILE;
use super::home_folder::home_folder;

/// Where the credentials file lives, in the home folder.
pub fn credentials_path() -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    Ok(home_folder()?.join(CREDENTIALS_FILE))
}
