/// Whether a name is safe as a server name and as a folder name: lowercase letters, digits and dashes, starting with a
/// letter.
pub fn is_valid_name(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next().is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
}
