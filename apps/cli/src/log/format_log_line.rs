use super::format_time::format_time;
use super::log_level::LogLevel;

const SERVER_WIDTH: usize = 12;
const DIM: &str = "2";
const SERVER_COLOR: &str = "36";

fn paint(code: &str, text: &str, color: bool) -> String {
    if color {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        String::from(text)
    }
}

/// One log line: the time, the level, the server (or `-`) and the message. Colors only when asked.
pub fn format_log_line(now: u64, level: LogLevel, server: Option<&str>, message: &str, color: bool) -> String {
    let time = paint(DIM, &format_time(now), color);
    let level = paint(level.color(), level.label(), color);
    let server = paint(
        SERVER_COLOR,
        &format!("{:<SERVER_WIDTH$}", server.unwrap_or("-")),
        color,
    );
    format!("{time} {level} {server} {message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_up_the_columns() {
        let line = format_log_line(0, LogLevel::Info, Some("cloudflare"), "connected", false);
        assert_eq!(line, "1970-01-01 00:00:00 INFO  cloudflare   connected");
        let line = format_log_line(0, LogLevel::Warn, None, "GET /x 404", false);
        assert_eq!(line, "1970-01-01 00:00:00 WARN  -            GET /x 404");
    }

    #[test]
    fn adds_color_only_when_asked() {
        assert!(!format_log_line(0, LogLevel::Info, None, "m", false).contains('\x1b'));
        assert!(format_log_line(0, LogLevel::Info, None, "m", true).contains("\x1b[32m"));
    }
}
