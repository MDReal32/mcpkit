use url::Url;

use crate::ManifestError;

/// Checks that a field holds a valid url.
pub fn check_url(field: &'static str, value: &str) -> Result<(), ManifestError> {
    Url::parse(value)
        .map(|_| ())
        .map_err(|_| ManifestError::InvalidUrl(field))
}
