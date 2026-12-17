use std::io::IsTerminal;

use usemcpkit_auth::unix_now;

use super::format_log_line::format_log_line;
use super::log_level::LogLevel;

/// Writes one line to the log (standard error). The message must hold no secret.
pub fn log_event(level: LogLevel, server: Option<&str>, message: &str) {
    let color = std::io::stderr().is_terminal();
    eprintln!("{}", format_log_line(unix_now(), level, server, message, color));
}
