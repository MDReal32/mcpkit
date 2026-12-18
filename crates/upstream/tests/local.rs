#![cfg(unix)]

use std::process::Command;
use std::time::Duration;

use serde_json::json;
use usemcpkit_upstream::{LocalClient, McpSession, UpstreamError};

/// A fake MCP program in `sh`: it answers by line, writes a notification before each answer, and never answers `slow`.
const FAKE_PROGRAM: &str = r#"
while IFS= read -r line; do
  case "$line" in
    *'"initialize"'*) echo '{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-06-18"}}' ;;
    *'"tools/list"'*)
      echo '{"jsonrpc":"2.0","method":"notifications/message","params":{}}'
      echo '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"jira_search"}]}}' ;;
    *'"tools/call"'*'"slow"'*) ;;
    *'"tools/call"'*) echo '{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"done"}]}}' ;;
    *'"stop"'*) exit 0 ;;
  esac
done
"#;

fn fake_program() -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(FAKE_PROGRAM);
    command
}

#[test]
fn lists_and_calls_tools_over_stdio() {
    let mut client = LocalClient::open(fake_program(), Duration::from_secs(5)).expect("open");
    let tools = client.list_tools().expect("tools");
    assert_eq!(tools, vec![json!({ "name": "jira_search" })]);
    let result = client.call_tool("jira_search", json!({})).expect("call");
    assert_eq!(result["content"][0]["text"], "done");
}

#[test]
fn a_program_that_does_not_answer_times_out() {
    let mut client = LocalClient::open(fake_program(), Duration::from_millis(300)).expect("open");
    client.list_tools().expect("tools");
    assert!(matches!(
        client.call_tool("slow", json!({})),
        Err(UpstreamError::Timeout)
    ));
}

#[test]
fn a_program_that_stops_is_closed() {
    let mut client = LocalClient::open(fake_program(), Duration::from_secs(5)).expect("open");
    assert!(matches!(client.request("stop", json!({})), Err(UpstreamError::Closed)));
}

#[test]
fn a_missing_program_cannot_be_started() {
    let command = Command::new("/nonexistent/usemcpkit-program");
    assert!(matches!(
        LocalClient::open(command, Duration::from_secs(1)),
        Err(UpstreamError::Program(_))
    ));
}
