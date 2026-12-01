use crate::BinaryUpdateResult;
use crate::binary_context::BinaryContext;
use crate::binary_error::BinaryError;
use crate::binary_upgrade::BinaryUpgrade;
use crate::install::{detect_package_manager_install, resolve_installed_binary_path};
use crate::update::read_binary_version::read_binary_version;
use crate::update::update_binary::update_binary;

/// Homebrew and winget installs are left to their package manager. Otherwise replaces ~/.usemcpkit/bin/usemcpkit, and the
/// server and the window next to it, with the latest published release. It prints nothing, so a server on stdio can run it.
pub async fn upgrade_installed_binary(context: &BinaryContext) -> Result<BinaryUpgrade, BinaryError> {
    if let Some(managed) = detect_package_manager_install(&context.exec_path)? {
        return Ok(BinaryUpgrade::PackageManaged {
            manager: managed.manager,
            upgrade_command: managed.upgrade_command,
        });
    }
    let path = resolve_installed_binary_path(&context.home_dir, context.target);
    let exists = path
        .try_exists()
        .map_err(|error| BinaryError(format!("cannot read {}: {error}", path.display())))?;
    if !exists {
        return Ok(BinaryUpgrade::NotInstalled { path });
    }
    let version = read_binary_version(&path).await?;
    Ok(match update_binary(context, &path, &version).await? {
        BinaryUpdateResult::Updated { from, to, .. } => BinaryUpgrade::Updated { from, to },
        BinaryUpdateResult::UpToDate { version } => BinaryUpgrade::UpToDate { version },
    })
}
