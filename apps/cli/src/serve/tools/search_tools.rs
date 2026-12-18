use serde_json::{Value, json};

use super::server_argument::server_argument;
use super::text_result::text_result;
use super::with_note::with_note;
use crate::serve::protocol::Progress;
use crate::serve::reach::with_server;
use crate::serve::{Gateway, ServeError};

/// Whether a tool matches a search: its name or description holds the query, ignoring case. No query matches all.
fn matches(tool: &Value, query: Option<&str>) -> bool {
    let Some(query) = query.map(str::to_lowercase) else {
        return true;
    };
    ["name", "description"].iter().any(|field| {
        tool.get(field)
            .and_then(Value::as_str)
            .is_some_and(|text| text.to_lowercase().contains(&query))
    })
}

/// The `search` tool: the tools of one server, optionally filtered by a query.
pub fn search_tools(gateway: &Gateway, arguments: &Value, progress: &Progress) -> Result<Value, ServeError> {
    let server = server_argument(arguments)?;
    let query = arguments.get("query").and_then(Value::as_str);
    let reached = with_server(gateway, server, progress, |client| client.list_tools())?;
    let found: Vec<Value> = reached.value.into_iter().filter(|tool| matches(tool, query)).collect();
    let text = serde_json::to_string_pretty(&json!(found)).map_err(|error| ServeError::Connect(error.to_string()))?;
    Ok(with_note(text_result(&text, false), reached.note))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_name_or_the_description_ignoring_case() {
        let tool = json!({ "name": "list_zones", "description": "Lists DNS Zones" });
        assert!(matches(&tool, None));
        assert!(matches(&tool, Some("ZONES")));
        assert!(matches(&tool, Some("dns")));
        assert!(!matches(&tool, Some("workers")));
    }
}
