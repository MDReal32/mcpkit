use super::consts::TOOL_ID_SEPARATOR;
use super::tools_scope::ToolsScope;

/// Reads the query of `codemode.tools`: a server name, or the start of a tool id (`github:list_`), which names the
/// server before the first `:` and the start of the tool names after it.
pub fn find_tools_scope(servers: &[String], query: &str) -> Result<ToolsScope, String> {
    let (server, prefix) = match query.split_once(TOOL_ID_SEPARATOR) {
        Some((server, prefix)) => (server, Some(String::from(prefix))),
        None => (query, None),
    };
    if !servers.iter().any(|name| name == server) {
        return Err(format!(
            "unknown server \"{server}\": pass a server id or the start of a tool id; servers: {}",
            servers.join(", ")
        ));
    }
    Ok(ToolsScope {
        server: String::from(server),
        prefix,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn servers() -> Vec<String> {
        vec![String::from("github"), String::from("jira/cybernet")]
    }

    #[test]
    fn reads_a_server_or_the_start_of_a_tool_id() {
        assert_eq!(
            find_tools_scope(&servers(), "github").expect("scope"),
            ToolsScope {
                server: String::from("github"),
                prefix: None
            }
        );
        assert_eq!(
            find_tools_scope(&servers(), "jira/cybernet:jira_get").expect("scope"),
            ToolsScope {
                server: String::from("jira/cybernet"),
                prefix: Some(String::from("jira_get"))
            }
        );
        assert!(find_tools_scope(&servers(), "gitlab").is_err());
    }
}
