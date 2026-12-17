use serde::Deserialize;

/// The replace form: a new personal access token.
#[derive(Debug, Deserialize)]
pub struct TokenForm {
    pub token: String,
}
