use serde_json::{Value, json};

/// A tool result with a note to the user as its first piece of text, when there is one.
pub fn with_note(mut result: Value, note: Option<String>) -> Value {
    let Some(note) = note else {
        return result;
    };
    if let Some(Value::Array(content)) = result.get_mut("content") {
        content.insert(0, json!({ "type": "text", "text": note }));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_note_first() {
        let result = json!({ "content": [{ "type": "text", "text": "done" }] });
        assert_eq!(with_note(result.clone(), None), result);
        let noted = with_note(result, Some(String::from("Installing")));
        assert_eq!(noted["content"][0]["text"], "Installing");
        assert_eq!(noted["content"][1]["text"], "done");
    }
}
