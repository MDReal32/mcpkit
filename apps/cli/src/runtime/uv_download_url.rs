use super::consts::UV_DOWNLOADS;

/// The url of the uv archive (`.tar.gz`) for this operating system and architecture, or `None` when there is none.
pub fn uv_download_url() -> Option<&'static str> {
    UV_DOWNLOADS
        .iter()
        .find(|(os, arch, _)| *os == std::env::consts::OS && *arch == std::env::consts::ARCH)
        .map(|(_, _, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::consts::UV_VERSION;

    #[test]
    fn every_url_is_of_the_pinned_release() {
        for (_, _, url) in UV_DOWNLOADS {
            assert!(url.contains(&format!("/download/{UV_VERSION}/")), "{url}");
            assert!(url.ends_with(".tar.gz"), "{url}");
        }
    }
}
