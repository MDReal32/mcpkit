use crate::{ManifestError, TokenPage};

/// Checks the token pages of a self-hosted product: at least one, each with a title, a path on the host and no empty
/// tip.
pub fn check_token_pages(pages: &[TokenPage]) -> Result<(), ManifestError> {
    if pages.is_empty() {
        return Err(ManifestError::EmptyField("self_hosted.token_pages"));
    }
    for page in pages {
        if page.title.trim().is_empty() {
            return Err(ManifestError::EmptyField("self_hosted.token_pages.title"));
        }
        if !page.path.starts_with('/') {
            return Err(ManifestError::InvalidPath("self_hosted.token_pages.path"));
        }
        if page.tip.as_ref().is_some_and(|tip| tip.trim().is_empty()) {
            return Err(ManifestError::EmptyField("self_hosted.token_pages.tip"));
        }
    }
    Ok(())
}
