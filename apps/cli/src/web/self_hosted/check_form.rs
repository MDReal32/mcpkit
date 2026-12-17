use serde::Deserialize;

/// The check of one product of the add form, before anything is saved.
#[derive(Debug, Deserialize)]
pub struct CheckForm {
    pub product: String,
    pub host: String,
    pub token: String,
}
