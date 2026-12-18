use serde_json::{Value, json};

use super::consts::{DEFAULT_PROTOCOL_VERSION, INVALID_PARAMS, METHOD_NOT_FOUND, SERVER_NAME};
use super::progress::Progress;
use crate::serve::Gateway;
use crate::serve::tools::{call_tool, tool_definitions};

/// Answers one JSON-RPC message. Notifications get no answer. `send` writes a message to the client before the answer,
/// such as the progress of a tool call.
pub fn handle_message(gateway: &Gateway, message: &Value, send: &dyn Fn(&Value)) -> Option<Value> {
    let id = message.get("id")?.clone();
    let method = message.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let outcome = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tool_definitions(gateway)),
        "tools/call" => match params.get("name").and_then(Value::as_str) {
            Some(name) => Ok(call_tool(
                gateway,
                name,
                params.get("arguments").unwrap_or(&Value::Null),
                &Progress::new(params.pointer("/_meta/progressToken"), send),
            )),
            None => Err(json!({ "code": INVALID_PARAMS, "message": "tools/call needs a tool name" })),
        },
        other => Err(json!({ "code": METHOD_NOT_FOUND, "message": format!("method \"{other}\" is not supported") })),
    };
    Some(match outcome {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::web::test_app;

    fn gateway(name: &str) -> Gateway {
        let (app, _) = test_app(name);
        Gateway::new(
            app,
            String::from("127.0.0.1:1"),
            std::env::temp_dir().join("usemcpkit-runtime-unused"),
        )
    }

    fn ask(gateway: &Gateway, message: Value) -> Value {
        handle_message(gateway, &message, &|_| {}).expect("an answer")
    }

    #[test]
    fn introduces_itself_and_echoes_the_protocol_version() {
        let gateway = gateway("initialize");
        let answer = ask(
            &gateway,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26" } }),
        );
        assert_eq!(answer["id"], 1);
        assert_eq!(answer["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(answer["result"]["serverInfo"]["name"], "UseMCPKit");
        assert!(answer["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn lists_search_and_execute_with_the_server_names() {
        let gateway = gateway("tools");
        let answer = ask(&gateway, json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
        let tools = answer["result"]["tools"].as_array().expect("tools");
        let names: Vec<_> = tools.iter().map(|tool| tool["name"].as_str().expect("name")).collect();
        assert_eq!(names, ["search", "execute"]);
        let description = tools[0]["inputSchema"]["properties"]["server"]["description"]
            .as_str()
            .expect("description");
        assert!(description.contains("cloudflare (Cloudflare)"));
    }

    #[test]
    fn a_notification_gets_no_answer() {
        let gateway = gateway("notification");
        assert!(
            handle_message(
                &gateway,
                &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                &|_| {}
            )
            .is_none()
        );
    }

    #[test]
    fn an_unknown_method_is_a_protocol_error() {
        let gateway = gateway("method");
        let answer = ask(
            &gateway,
            json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list" }),
        );
        assert_eq!(answer["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn an_unknown_server_is_an_error_result_that_names_the_known_ones() {
        let gateway = gateway("unknown");
        let answer = ask(
            &gateway,
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "search", "arguments": { "server": "nothing" } } }),
        );
        assert_eq!(answer["result"]["isError"], true);
        let text = answer["result"]["content"][0]["text"].as_str().expect("text");
        assert!(text.contains("no server named \"nothing\""));
        assert!(text.contains("cloudflare"));
    }

    #[test]
    fn a_missing_server_argument_is_an_error_result() {
        let gateway = gateway("argument");
        let answer = ask(
            &gateway,
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "execute", "arguments": {} } }),
        );
        assert_eq!(answer["result"]["isError"], true);
        assert!(
            answer["result"]["content"][0]["text"]
                .as_str()
                .expect("text")
                .contains("\"server\"")
        );
    }
}
