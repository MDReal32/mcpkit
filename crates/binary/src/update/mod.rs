mod auto_update_binary;
mod check_for_binary_update;
mod parse_binary_version;
mod read_binary_version;
mod read_update_state;
mod resolve_update_state_path;
mod update_binary;
mod update_state;
mod upgrade_installed_binary;
mod write_update_state;

pub use auto_update_binary::auto_update_binary;
pub use check_for_binary_update::check_for_binary_update;
pub use update_binary::update_binary;
pub use upgrade_installed_binary::upgrade_installed_binary;
