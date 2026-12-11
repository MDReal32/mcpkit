use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// A server definition that cannot be used.
#[derive(Debug)]
pub enum ManifestError {
    /// The TOML is malformed or does not match the format.
    Invalid(toml::de::Error),
    /// A field is present but empty.
    EmptyField(&'static str),
    /// A timeout is zero seconds.
    ZeroTimeout(&'static str),
}

impl Display for ManifestError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Invalid(error) => write!(formatter, "invalid server definition: {error}"),
            Self::EmptyField(field) => write!(formatter, "server definition field `{field}` is empty"),
            Self::ZeroTimeout(field) => write!(
                formatter,
                "server definition field `{field}` must be more than zero seconds"
            ),
        }
    }
}

impl Error for ManifestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid(error) => Some(error),
            Self::EmptyField(_) | Self::ZeroTimeout(_) => None,
        }
    }
}
