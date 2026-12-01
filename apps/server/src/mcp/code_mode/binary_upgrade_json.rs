use serde_json::{Value, json};
use usemcpkit_binary::BinaryUpgrade;

/// What `codemode.upgrade()` reports for the binaries; `status` names the case.
pub fn binary_upgrade_json(upgrade: &BinaryUpgrade) -> Value {
    match upgrade {
        BinaryUpgrade::PackageManaged {
            manager,
            upgrade_command,
        } => json!({ "status": "package-managed", "manager": manager, "upgradeCommand": upgrade_command }),
        BinaryUpgrade::NotInstalled { path } => {
            json!({ "status": "not-installed", "path": path.display().to_string() })
        }
        BinaryUpgrade::UpToDate { version } => json!({ "status": "up-to-date", "version": version }),
        BinaryUpgrade::Updated { from, to } => json!({ "status": "updated", "from": from, "to": to }),
    }
}
