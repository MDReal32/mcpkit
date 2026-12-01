use std::path::PathBuf;

/// What `usemcpkit upgrade` did to the installed binaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BinaryUpgrade {
    /// Homebrew or winget owns the install, so the binaries were left to it.
    PackageManaged {
        manager: String,
        upgrade_command: String,
    },
    /// Nothing is installed at the usual place.
    NotInstalled {
        path: PathBuf,
    },
    UpToDate {
        version: String,
    },
    Updated {
        from: String,
        to: String,
    },
}
