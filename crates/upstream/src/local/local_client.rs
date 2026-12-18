use std::io::Write;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::read_lines::read_lines;
use crate::protocol::answer_of;
use crate::{McpSession, UpstreamError};

/// A local program that serves MCP over stdio, one JSON-RPC message per line. The program stops when the client is
/// dropped.
#[derive(Debug)]
pub struct LocalClient {
    child: Child,
    input: ChildStdin,
    lines: Receiver<String>,
    timeout: Duration,
    next_id: u64,
}

impl LocalClient {
    /// Starts the program and opens the session. What the program writes to its error output is dropped.
    pub fn open(mut command: Command, timeout: Duration) -> Result<Self, UpstreamError> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(UpstreamError::Program)?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(UpstreamError::Closed);
        };
        let mut client = Self {
            child,
            input,
            lines: read_lines(output),
            timeout,
            next_id: 1,
        };
        client.handshake()?;
        Ok(client)
    }

    fn write(&mut self, message: &Value) -> Result<(), UpstreamError> {
        writeln!(self.input, "{message}")
            .and_then(|()| self.input.flush())
            .map_err(|_| UpstreamError::Closed)
    }
}

impl McpSession for LocalClient {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, UpstreamError> {
        let id = self.next_id;
        self.next_id += 1;
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        let deadline = Instant::now() + self.timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = match self.lines.recv_timeout(left) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => return Err(UpstreamError::Timeout),
                Err(RecvTimeoutError::Disconnected) => return Err(UpstreamError::Closed),
            };
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if let Some(answer) = answer_of(&message, id) {
                return answer;
            }
        }
    }

    fn notify(&mut self, method: &str) -> Result<(), UpstreamError> {
        self.write(&json!({ "jsonrpc": "2.0", "method": method }))
    }
}

impl Drop for LocalClient {
    /// Stops the program. It may have stopped already, so a failure to stop it is not an error.
    fn drop(&mut self) {
        if self.child.kill().is_ok() {
            let _ = self.child.wait();
        }
    }
}
