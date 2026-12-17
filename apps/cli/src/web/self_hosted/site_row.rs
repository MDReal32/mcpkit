use serde::Serialize;

use super::host_row::HostRow;

/// A self-hosted site the user added, with its products.
#[derive(Debug, Serialize)]
pub struct SiteRow {
    pub name: String,
    pub hosts: Vec<HostRow>,
}
