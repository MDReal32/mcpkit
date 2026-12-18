use std::rc::Rc;

use serde_json::{Value, json};

use super::consts::{DEFAULT_PROTOCOL_VERSION, INVALID_PARAMS, METHOD_NOT_FOUND, SERVER_NAME};
use super::progress::Progress;
use crate::serve::Gateway;
use crate::serve::tools::{call_tool, tool_definitions};

/// Answers one JSON-RPC message. Notifications get no answer. `send` writes a message to the client before the answer,
/// such as the progress of a tool call.
pub fn handle_message(gateway: &Rc<Gateway>, message: &Value, send: &Rc<dyn Fn(&Value)>) -> Option<Value> {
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
                Progress::new(params.pointer("/_meta/progressToken").cloned(), Rc::clone(send)),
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

    fn gateway(name: &str) -> Rc<Gateway> {
        let (app, _) = test_app(name);
        Rc::new(Gateway::new(
            app,
            String::from("127.0.0.1:1"),
            std::env::temp_dir().join("usemcpkit-runtime-unused"),
        ))
    }

    fn silent() -> Rc<dyn Fn(&Value)> {
        Rc::new(|_: &Value| {})
    }

    fn ask(gateway: &Rc<Gateway>, message: Value) -> Value {
        handle_message(gateway, &message, &silent()).expect("an answer")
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

    fn run(gateway: &Rc<Gateway>, tool: &str, code: &str) -> Value {
        let answer = ask(
            gateway,
            json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": tool, "arguments": { "code": code } } }),
        );
        answer["result"].clone()
    }

    fn text(result: &Value) -> String {
        result["content"]
            .as_array()
            .expect("content")
            .iter()
            .filter_map(|item| item["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn lists_search_and_execute_with_the_servers() {
        let gateway = gateway("tools");
        let answer = ask(&gateway, json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
        let tools = answer["result"]["tools"].as_array().expect("tools");
        let names: Vec<_> = tools.iter().map(|tool| tool["name"].as_str().expect("name")).collect();
        assert_eq!(names, ["search", "execute"]);
        assert!(
            tools[0]["description"]
                .as_str()
                .expect("description")
                .contains("- cloudflare: Cloudflare")
        );
        assert_eq!(tools[1]["inputSchema"]["required"], json!(["code"]));
        assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
    }

    #[test]
    fn a_notification_gets_no_answer() {
        let gateway = gateway("notification");
        assert!(
            handle_message(
                &gateway,
                &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                &silent()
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
    fn search_runs_code_and_returns_what_it_returned_with_the_console() {
        let gateway = gateway("search-code");
        let result = run(
            &gateway,
            "search",
            "async () => { console.log(\"looking\", 1); return (await codemode.servers()).map((server) => server.id); }",
        );
        assert_eq!(result["structuredContent"]["result"], json!(["cloudflare"]));
        assert_eq!(text(&result), "--- console ---\nlooking 1");
        assert!(result.get("isError").is_none());
    }

    #[test]
    fn search_cannot_call_tools() {
        let gateway = gateway("search-call");
        let result = run(&gateway, "search", "async () => codemode.call(\"cloudflare:whoami\")");
        assert_eq!(result["isError"], true);
        assert!(text(&result).contains("only available in the execute tool"));
    }

    #[test]
    fn add_site_runs_only_in_execute_and_only_for_self_hosted_servers() {
        let gateway = gateway("add-site");
        let code = "async () => codemode.addSite(\"cloudflare\", { host: \"cf.company.com\" })";
        let in_search = run(&gateway, "search", code);
        assert!(text(&in_search).contains("only available in the execute tool"));
        let in_execute = run(&gateway, "execute", code);
        assert_eq!(in_execute["isError"], true);
        assert!(text(&in_execute).contains("cloudflare has no self-hosted sites"));
    }

    #[test]
    fn an_unknown_server_is_an_error_that_names_the_known_ones() {
        let gateway = gateway("unknown");
        let result = run(&gateway, "execute", "async () => codemode.tools(\"nothing\")");
        assert_eq!(result["isError"], true);
        let text = text(&result);
        assert!(text.contains("unknown server \"nothing\""), "{text}");
        assert!(text.contains("cloudflare"), "{text}");
    }

    #[test]
    fn code_that_throws_or_is_no_function_is_an_error_result() {
        let gateway = gateway("throws");
        let thrown = run(&gateway, "execute", "async () => { throw new Error(\"boom\"); }");
        assert_eq!(thrown["isError"], true);
        assert!(text(&thrown).contains("boom"));
        let not_function = run(&gateway, "execute", "42");
        assert!(text(&not_function).contains("must be an async arrow function"));
    }

    #[test]
    fn a_missing_code_argument_is_an_error_result() {
        let gateway = gateway("argument");
        let answer = ask(
            &gateway,
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "execute", "arguments": {} } }),
        );
        assert_eq!(answer["result"]["isError"], true);
        assert!(text(&answer["result"]).contains("\"code\""));
    }
}
