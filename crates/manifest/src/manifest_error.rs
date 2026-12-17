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
    /// The name is not lowercase letters, digits and dashes starting with a letter.
    InvalidName(String),
    /// The section is not lowercase letters, digits and dashes starting with a letter. It names the folder of the
    /// definition's file.
    InvalidSection(String),
    /// A field that must be a url is not one.
    InvalidUrl(&'static str),
    /// The definition could not be written as TOML.
    Write(toml::ser::Error),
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
            Self::InvalidName(name) => write!(
                formatter,
                "server definition name `{name}` must be lowercase letters, digits and dashes, starting with a letter"
            ),
            Self::InvalidSection(section) => write!(
                formatter,
                "server definition section `{section}` must be names of lowercase letters, digits and dashes, starting with a letter, separated by `/`"
            ),
            Self::InvalidUrl(field) => write!(formatter, "server definition field `{field}` is not a url"),
            Self::Write(error) => write!(formatter, "server definition could not be written: {error}"),
        }
    }
}

impl Error for ManifestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::EmptyField(_)
            | Self::ZeroTimeout(_)
            | Self::InvalidName(_)
            | Self::InvalidSection(_)
            | Self::InvalidUrl(_) => None,
        }
    }
}
