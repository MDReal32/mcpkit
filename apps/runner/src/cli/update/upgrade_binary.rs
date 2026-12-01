use crate::cli::consts::{EXIT_FAILURE, EXIT_SUCCESS};
use crate::cli::update::create_binary_context::create_binary_context;
use usemcpkit_binary::{BinaryUpgrade, upgrade_installed_binary};

/// Homebrew and winget installs are left to their package manager. Otherwise replaces ~/.usemcpkit/bin/usemcpkit, and the
/// server next to it, with the latest published release.
pub async fn upgrade_binary() -> Result<i32, String> {
    let context = create_binary_context()?;
    match upgrade_installed_binary(&context).await.map_err(|error| error.0)? {
        BinaryUpgrade::PackageManaged {
            manager,
            upgrade_command,
        } => {
            println!("usemcpkit was installed with {manager}; update it with \"{upgrade_command}\"");
            Ok(EXIT_SUCCESS)
        }
        BinaryUpgrade::NotInstalled { path } => {
            eprintln!(
                "usemcpkit is not installed at {}: run \"usemcpkit install\" first",
                path.display()
            );
            Ok(EXIT_FAILURE)
        }
        BinaryUpgrade::Updated { from, to } => {
            println!("updated {from} -> {to}. Restart the clients to use it.");
            Ok(EXIT_SUCCESS)
        }
        BinaryUpgrade::UpToDate { version } => {
            println!("usemcpkit {version} is the latest version");
            Ok(EXIT_SUCCESS)
        }
    }
}
