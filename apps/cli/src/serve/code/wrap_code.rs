use super::consts::{CODE_PLACEHOLDER, WRAPPER};

/// The script that runs the model's function and evaluates to a promise of the JSON of what it returned.
pub fn wrap_code(code: &str) -> String {
    WRAPPER.replace(CODE_PLACEHOLDER, &format!("({})", code.trim()))
}
