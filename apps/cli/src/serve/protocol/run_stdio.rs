use std::error::Error;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

use serde_json::{Value, json};

use super::consts::PARSE_ERROR;
use super::handle_message::handle_message;
use crate::log::{LogLevel, log_event};
use crate::serve::Gateway;

/// Writes one JSON-RPC message as one line on standard output.
fn write_message(message: &Value) -> io::Result<()> {
    let mut output = io::stdout().lock();
    writeln!(output, "{message}")?;
    output.flush()
}

/// Reads one JSON-RPC message per line from standard input and answers on standard output until the input ends.
pub fn run_stdio(gateway: &Rc<Gateway>) -> Result<(), Box<dyn Error + Send + Sync>> {
    let send: Rc<dyn Fn(&Value)> = Rc::new(|message: &Value| {
        if let Err(error) = write_message(message) {
            log_event(LogLevel::Warn, None, &format!("a notification was not sent: {error}"));
        }
    });
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(message) => handle_message(gateway, &message, &send),
            Err(error) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": PARSE_ERROR, "message": error.to_string() },
            })),
        };
        if let Some(answer) = answer {
            write_message(&answer)?;
        }
    }
    Ok(())
}
