use super::consts::{INSTALL_NOTE_END, INSTALL_NOTE_MIDDLE, INSTALL_NOTE_START};

/// What the user is told while a local program is installed on its first use.
pub fn install_note(package: &str, server: &str) -> String {
    format!("{INSTALL_NOTE_START}{package}{INSTALL_NOTE_MIDDLE}{server}{INSTALL_NOTE_END}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_package_and_the_server() {
        assert_eq!(
            install_note("mcp-atlassian", "jira/cybernet"),
            "Installing mcp-atlassian for jira/cybernet on first use. This takes about a minute."
        );
    }
}
