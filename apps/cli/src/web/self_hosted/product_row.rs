use serde::Serialize;
use usemcpkit_manifest::TokenPage;

/// A product a self-hosted site can have, for the add form.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductRow<'a> {
    pub name: &'a str,
    pub title: &'a str,
    /// The pages on the host where the user creates a personal access token.
    pub token_pages: &'a [TokenPage],
}
