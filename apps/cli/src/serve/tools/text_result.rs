use serde_json::{Value, json};

/// A tool result that holds one piece of text.
pub fn text_result(text: &str, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}
