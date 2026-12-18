use std::collections::BTreeMap;

use super::stored_host::StoredHost;

/// The hosts the user added under one name (`cybernet`), by product (`jira`, `confluence`).
pub type SelfHostedSite = BTreeMap<String, StoredHost>;
