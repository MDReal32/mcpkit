use serde::Deserialize;

/// One product of the add form: the host the user typed and its personal access token.
#[derive(Debug, Deserialize)]
pub struct HostForm {
    pub host: String,
    pub token: String,
}
