use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// Why a local program could not be installed.
#[derive(Debug)]
pub enum RuntimeError {
    /// uv has no release for this platform that usemcpkit can unpack.
    UnsupportedPlatform,
    /// A download failed.
    Download(reqwest::Error),
    /// The downloaded uv does not match its published checksum.
    Checksum,
    /// A file could not be read or written.
    Io(std::io::Error),
    /// `uv tool install` failed. Holds the end of what it wrote.
    Install(String),
}

impl Display for RuntimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::UnsupportedPlatform => write!(formatter, "local programs are not supported on this platform yet"),
            Self::Download(error) => write!(formatter, "the download of uv failed: {error}"),
            Self::Checksum => write!(formatter, "the downloaded uv does not match its checksum"),
            Self::Io(error) => write!(formatter, "the local program could not be installed: {error}"),
            Self::Install(output) => write!(formatter, "the local program could not be installed: {output}"),
        }
    }
}

impl Error for RuntimeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Download(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::UnsupportedPlatform | Self::Checksum | Self::Install(_) => None,
        }
    }
}

impl From<reqwest::Error> for RuntimeError {
    fn from(error: reqwest::Error) -> Self {
        Self::Download(error)
    }
}

impl From<std::io::Error> for RuntimeError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
