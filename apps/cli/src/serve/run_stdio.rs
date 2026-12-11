use std::error::Error;
use std::io::{self, BufRead, Write};

use serde_json::{Value, json};

use super::consts::PARSE_ERROR;
use super::gateway::Gateway;
use super::handle_message::handle_message;

/// Reads one JSON-RPC message per line from standard input and answers on standard output until the input ends.
pub fn run_stdio(gateway: &Gateway) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(message) => handle_message(gateway, &message),
            Err(error) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": PARSE_ERROR, "message": error.to_string() },
            })),
        };
        if let Some(answer) = answer {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
    Ok(())
}
