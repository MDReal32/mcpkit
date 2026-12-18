use serde_json::{Value, json};

use super::code_run::CodeRun;
use super::consts::CONSOLE_HEADING;
use super::create_structured_content::create_structured_content;
use super::truncate_output::truncate_output;

/// The MCP result of a run. What the function returned is only in `structuredContent.result`, exactly as returned;
/// `content` holds text items only: the notes to the user, the console lines, and a thrown error, which makes it an
/// `isError` result.
pub fn create_code_result(run: CodeRun) -> Value {
    let mut content: Vec<Value> = run
        .notes
        .into_iter()
        .map(|note| json!({ "type": "text", "text": note }))
        .collect();
    if !run.logs.is_empty() {
        let console = format!("{CONSOLE_HEADING}\n{}", run.logs.join("\n"));
        content.push(json!({ "type": "text", "text": truncate_output(console) }));
    }
    let mut result = json!({});
    match run.result {
        Ok(Some(json)) => result["structuredContent"] = create_structured_content(&json),
        Ok(None) => {}
        Err(error) => {
            content.push(json!({ "type": "text", "text": truncate_output(error) }));
            result["isError"] = json!(true);
        }
    }
    result["content"] = Value::Array(content);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(result: Result<Option<String>, String>, logs: &[&str], notes: &[&str]) -> CodeRun {
        CodeRun {
            result,
            logs: logs.iter().map(|line| String::from(*line)).collect(),
            notes: notes.iter().map(|note| String::from(*note)).collect(),
        }
    }

    #[test]
    fn puts_the_returned_value_in_structured_content_only() {
        assert_eq!(
            create_code_result(run(Ok(Some(String::from(r#"{"a":1}"#))), &["one"], &[])),
            json!({
                "content": [{ "type": "text", "text": "--- console ---\none" }],
                "structuredContent": { "result": { "a": 1 } },
            })
        );
        assert_eq!(create_code_result(run(Ok(None), &[], &[])), json!({ "content": [] }));
    }

    #[test]
    fn puts_notes_first_and_marks_a_thrown_error() {
        assert_eq!(
            create_code_result(run(Err(String::from("boom")), &[], &["Installing"])),
            json!({
                "content": [{ "type": "text", "text": "Installing" }, { "type": "text", "text": "boom" }],
                "isError": true,
            })
        );
    }
}
