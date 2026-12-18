/// Whether a name is safe as a package name and as a file name: letters, digits, dots, dashes and underscores, starting
/// with a letter or a digit.
pub fn is_valid_file_name(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next().is_some_and(|first| first.is_ascii_alphanumeric())
        && characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_paths_and_hidden_names() {
        assert!(is_valid_file_name("mcp-atlassian"));
        assert!(is_valid_file_name("mcp_atlassian.cli"));
        assert!(!is_valid_file_name(""));
        assert!(!is_valid_file_name(".hidden"));
        assert!(!is_valid_file_name("../bin"));
        assert!(!is_valid_file_name("bin/uv"));
    }
}
