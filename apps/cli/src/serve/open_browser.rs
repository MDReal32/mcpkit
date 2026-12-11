use std::io;
use std::process::{Command, Stdio};

/// The program and arguments that open a url in the default browser.
fn launcher(url: &str) -> (&'static str, Vec<String>) {
    if cfg!(target_os = "macos") {
        ("open", vec![String::from(url)])
    } else if cfg!(target_os = "windows") {
        (
            "rundll32",
            vec![String::from("url.dll,FileProtocolHandler"), String::from(url)],
        )
    } else {
        ("xdg-open", vec![String::from(url)])
    }
}

/// Opens a url in the default browser. Standard output stays untouched: it carries the MCP messages.
pub fn open_browser(url: &str) -> io::Result<()> {
    let (program, arguments) = launcher(url);
    let status = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{program} exited with {status}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_is_one_argument_and_never_goes_through_a_shell() {
        let (_, arguments) = launcher("https://example.org/a?b=1&c=2");
        assert_eq!(
            arguments.last().map(String::as_str),
            Some("https://example.org/a?b=1&c=2")
        );
    }
}
