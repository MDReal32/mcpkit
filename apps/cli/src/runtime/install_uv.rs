use std::fs;
use std::path::{Path, PathBuf};

use reqwest::blocking::Client;

use super::consts::{UV_FOLDER, UV_VERSION};
use super::download::download;
use super::runtime_error::RuntimeError;
use super::sha256_hex::sha256_hex;
use super::unpack_uv::unpack_uv;
use super::uv_download_url::uv_download_url;

/// usemcpkit's own uv, downloaded into the runtime folder the first time and checked against its published checksum.
/// The user's uv is never used or changed.
pub fn install_uv(http: &Client, runtime: &Path) -> Result<PathBuf, RuntimeError> {
    let folder = runtime.join(UV_FOLDER).join(UV_VERSION);
    let uv = folder.join("uv");
    if uv.is_file() {
        return Ok(uv);
    }
    let url = uv_download_url().ok_or(RuntimeError::UnsupportedPlatform)?;
    let bytes = download(http, url)?;
    let checksum = String::from_utf8_lossy(&download(http, &format!("{url}.sha256"))?).into_owned();
    if checksum.split_whitespace().next() != Some(sha256_hex(&bytes).as_str()) {
        return Err(RuntimeError::Checksum);
    }
    fs::create_dir_all(&folder)?;
    unpack_uv(&bytes, &uv)?;
    Ok(uv)
}
