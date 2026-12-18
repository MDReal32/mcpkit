use serde_json::Value;

use crate::UpstreamError;

/// The result a JSON-RPC message carries for a request, or `None` when the message answers another request or none.
pub fn answer_of(message: &Value, id: u64) -> Option<Result<Value, UpstreamError>> {
    if message.get("id").and_then(Value::as_u64) != Some(id) {
        return None;
    }
    if let Some(error) = message.get("error") {
        return Some(Err(UpstreamError::Rpc {
            code: error.get("code").and_then(Value::as_i64).unwrap_or_default(),
            message: error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("no message")
                .to_owned(),
        }));
    }
    Some(
        message
            .get("result")
            .cloned()
            .ok_or_else(|| UpstreamError::Protocol(String::from("the answer has no result"))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn skips_messages_for_other_requests() {
        assert!(answer_of(&json!({ "jsonrpc": "2.0", "method": "notifications/message" }), 1).is_none());
        assert!(answer_of(&json!({ "jsonrpc": "2.0", "id": 2, "result": {} }), 1).is_none());
        assert!(answer_of(&json!({ "jsonrpc": "2.0", "id": 1, "result": {} }), 1).is_some());
    }
}
