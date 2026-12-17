use serde::Serialize;
use usemcpkit_auth::{ConnectionState, unix_now};
use usemcpkit_manifest::Permissions;

use super::web_app::WebApp;
use super::web_error::WebError;

/// One line of the servers table.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerRow<'a> {
    name: &'a str,
    title: &'a str,
    section: &'a str,
    auth: &'static str,
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    permissions_url: Option<&'a str>,
}

/// The `/api/servers` body: every server with its sign-in state.
pub fn server_rows(app: &WebApp) -> Result<String, WebError> {
    let now = unix_now();
    let mut rows = Vec::with_capacity(app.definitions.len());
    for definition in &app.definitions {
        let token = app.store.token(&definition.name)?;
        rows.push(ServerRow {
            name: &definition.name,
            title: &definition.title,
            section: &definition.section,
            auth: definition.auth.label(),
            state: ConnectionState::of(token.as_ref(), now).label(),
            permissions_url: match &definition.permissions {
                Some(Permissions::Url { url }) => Some(url),
                None => None,
            },
        });
    }
    Ok(serde_json::to_string(&rows)?)
}
