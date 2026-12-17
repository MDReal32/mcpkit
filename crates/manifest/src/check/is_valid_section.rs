use super::is_valid_name::is_valid_name;

/// Whether a section is a path of valid names, from the top level down, separated by `/` (`orgs/atlassian`).
pub fn is_valid_section(section: &str) -> bool {
    section.split('/').all(is_valid_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_one_level_and_deeper_levels() {
        assert!(is_valid_section("cloud"));
        assert!(is_valid_section("orgs/atlassian"));
    }

    #[test]
    fn refuses_empty_levels_and_paths_out_of_the_folder() {
        for section in [
            "",
            "/orgs",
            "orgs/",
            "orgs//atlassian",
            "git/../x",
            "./git",
            "Orgs/atlassian",
        ] {
            assert!(!is_valid_section(section), "{section}");
        }
    }
}
