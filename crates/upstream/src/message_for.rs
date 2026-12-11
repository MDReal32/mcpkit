use serde_json::Value;

use crate::UpstreamError;

/// Finds the JSON-RPC message that answers a request in a response body (plain JSON or server-sent events) and
/// returns its result.
pub fn message_for(body: &str, event_stream: bool, id: u64) -> Result<Value, UpstreamError> {
    let candidates = if event_stream {
        events(body)
    } else {
        vec![String::from(body)]
    };
    for candidate in candidates {
        let Ok(message) = serde_json::from_str::<Value>(&candidate) else {
            continue;
        };
        let messages = match message {
            Value::Array(messages) => messages,
            single => vec![single],
        };
        for message in messages {
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(UpstreamError::Rpc {
                    code: error.get("code").and_then(Value::as_i64).unwrap_or_default(),
                    message: error
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("no message")
                        .to_owned(),
                });
            }
            return message
                .get("result")
                .cloned()
                .ok_or_else(|| UpstreamError::Protocol(String::from("the answer has no result")));
        }
    }
    Err(UpstreamError::Protocol(format!("no answer to request {id}")))
}

/// The data of every event of a server-sent events body.
fn events(body: &str) -> Vec<String> {
    let mut events = Vec::new();
    let mut data: Vec<&str> = Vec::new();
    for line in body.lines() {
        if line.is_empty() {
            if !data.is_empty() {
                events.push(data.join("\n"));
                data.clear();
            }
        } else if let Some(value) = line.strip_prefix("data:") {
            data.push(value.strip_prefix(' ').unwrap_or(value));
        }
    }
    if !data.is_empty() {
        events.push(data.join("\n"));
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_plain_json_answer() {
        let body = r#"{"jsonrpc":"2.0","id":3,"result":{"ok":true}}"#;
        assert_eq!(message_for(body, false, 3).expect("result")["ok"], true);
    }

    #[test]
    fn reads_the_matching_event_and_skips_the_others() {
        let body = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\nevent: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{\"tools\":[]}}\n\n";
        assert_eq!(
            message_for(body, true, 7).expect("result")["tools"],
            serde_json::json!([])
        );
    }

    #[test]
    fn reads_the_last_event_without_a_blank_line() {
        let body = "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}";
        assert!(message_for(body, true, 1).is_ok());
    }

    #[test]
    fn turns_a_rpc_error_into_an_error() {
        let body = r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"bad"}}"#;
        match message_for(body, false, 2) {
            Err(UpstreamError::Rpc { code, message }) => {
                assert_eq!(code, -32602);
                assert_eq!(message, "bad");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_missing_answer_is_a_protocol_error() {
        let body = r#"{"jsonrpc":"2.0","id":9,"result":{}}"#;
        assert!(matches!(message_for(body, false, 1), Err(UpstreamError::Protocol(_))));
    }
}
