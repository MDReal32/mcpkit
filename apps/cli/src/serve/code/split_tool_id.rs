use super::consts::TOOL_ID_SEPARATOR;

/// The server and the tool name of a tool id (`jira/cybernet:jira_search`).
pub fn split_tool_id(id: &str) -> Result<(&str, &str), String> {
    id.split_once(TOOL_ID_SEPARATOR)
        .filter(|(server, tool)| !server.is_empty() && !tool.is_empty())
        .ok_or_else(|| format!("\"{id}\" is not a tool id: use \"server:tool\", as codemode.tools lists them"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_the_first_separator() {
        assert_eq!(
            split_tool_id("jira/cybernet:jira_search"),
            Ok(("jira/cybernet", "jira_search"))
        );
        assert_eq!(split_tool_id("a:b:c"), Ok(("a", "b:c")));
        assert!(split_tool_id("github").is_err());
        assert!(split_tool_id(":get_me").is_err());
    }
}
