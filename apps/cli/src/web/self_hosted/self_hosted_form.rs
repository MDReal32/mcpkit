use std::collections::BTreeMap;

use serde::Deserialize;

use super::host_form::HostForm;

/// The add form: the name of the site and its products by name. A product the user left empty is not sent. A form
/// opened for `codemode.addSite` sends its session, which the save ends.
#[derive(Debug, Deserialize)]
pub struct SelfHostedForm {
    pub name: String,
    pub products: BTreeMap<String, HostForm>,
    #[serde(default)]
    pub session: Option<String>,
}
