use serde::Serialize;

/// A product a self-hosted site can have, for the add form.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductRow<'a> {
    pub name: &'a str,
    pub title: &'a str,
    /// The path on the host where the user creates a personal access token.
    pub token_page: &'a str,
}
