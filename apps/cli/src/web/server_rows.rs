use serde::Serialize;
use usemcpkit_auth::{ConnectionState, unix_now};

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
        });
    }
    Ok(serde_json::to_string(&rows)?)
}
