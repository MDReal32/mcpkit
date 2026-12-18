use super::is_valid_file_name::is_valid_file_name;
use super::is_valid_variable::is_valid_variable;
use crate::{LocalProgram, ManifestError, version_numbers};

/// Checks the local program of a self-hosted product: a package and a command that are plain names, a pinned version
/// and environment variable names.
pub fn check_local_program(program: &LocalProgram) -> Result<(), ManifestError> {
    let names = [
        ("self_hosted.local_program.package", &program.package),
        ("self_hosted.local_program.executable", &program.executable),
    ];
    for (field, name) in names {
        if !is_valid_file_name(name) {
            return Err(ManifestError::InvalidFileName(field));
        }
    }
    if version_numbers(&program.version).is_none() {
        return Err(ManifestError::InvalidVersion("self_hosted.local_program.version"));
    }
    let variables = [
        ("self_hosted.local_program.url_variable", &program.url_variable),
        ("self_hosted.local_program.token_variable", &program.token_variable),
    ];
    for (field, variable) in variables {
        if !is_valid_variable(variable) {
            return Err(ManifestError::InvalidVariable(field));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program() -> LocalProgram {
        LocalProgram {
            package: String::from("mcp-atlassian"),
            version: String::from("0.24.10"),
            executable: String::from("mcp-atlassian"),
            url_variable: String::from("JIRA_URL"),
            token_variable: String::from("JIRA_PERSONAL_TOKEN"),
        }
    }

    #[test]
    fn accepts_a_valid_program() {
        assert!(check_local_program(&program()).is_ok());
    }

    #[test]
    fn refuses_a_program_that_breaks_a_rule() {
        let mut path = program();
        path.executable = String::from("../uv");
        assert!(matches!(
            check_local_program(&path),
            Err(ManifestError::InvalidFileName("self_hosted.local_program.executable"))
        ));
        let mut latest = program();
        latest.version = String::from("latest");
        assert!(matches!(
            check_local_program(&latest),
            Err(ManifestError::InvalidVersion("self_hosted.local_program.version"))
        ));
        let mut variable = program();
        variable.token_variable = String::from("jira token");
        assert!(matches!(
            check_local_program(&variable),
            Err(ManifestError::InvalidVariable(
                "self_hosted.local_program.token_variable"
            ))
        ));
    }
}
