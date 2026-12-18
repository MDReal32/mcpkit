/// Whether a name is an environment variable name: uppercase letters, digits and underscores, starting with a letter.
pub fn is_valid_variable(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next().is_some_and(|first| first.is_ascii_uppercase())
        && characters.all(|character| character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_uppercase_names_only() {
        assert!(is_valid_variable("JIRA_PERSONAL_TOKEN"));
        assert!(!is_valid_variable("jira_url"));
        assert!(!is_valid_variable("1_URL"));
        assert!(!is_valid_variable("JIRA-URL"));
    }
}
