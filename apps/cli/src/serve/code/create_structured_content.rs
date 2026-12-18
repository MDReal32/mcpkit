use serde_json::{Value, json};

use super::consts::STRUCTURED_RESULT_KEY;

/// The `structuredContent` of a run: the value the function returned, exactly as returned and uncut, under
/// [`STRUCTURED_RESULT_KEY`], since MCP requires `structuredContent` to be an object whatever the value is. Text that is
/// not JSON is that text as a string.
pub fn create_structured_content(json: &str) -> Value {
    let value = serde_json::from_str(json).unwrap_or_else(|_| Value::String(String::from(json)));
    json!({ STRUCTURED_RESULT_KEY: value })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_returned_value_under_result_as_it_is() {
        assert_eq!(
            create_structured_content(r#"{"a":1,"result":2}"#),
            json!({ "result": { "a": 1, "result": 2 } })
        );
        assert_eq!(create_structured_content("[1,2]"), json!({ "result": [1, 2] }));
        assert_eq!(create_structured_content("not json"), json!({ "result": "not json" }));
    }
}
