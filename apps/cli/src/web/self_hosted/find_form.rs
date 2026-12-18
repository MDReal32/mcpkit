use serde::Deserialize;

/// The host of one product of the add form, looked up while it is typed, before a token is given.
#[derive(Debug, Deserialize)]
pub struct FindForm {
    pub product: String,
    pub host: String,
}
