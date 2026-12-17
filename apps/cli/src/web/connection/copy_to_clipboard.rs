use std::io::{self, ErrorKind, Write};
use std::process::{Command, Stdio};

/// The programs that put text on the clipboard of this system, in the order they are tried.
fn programs() -> Vec<(&'static str, &'static [&'static str])> {
    if cfg!(target_os = "macos") {
        vec![("pbcopy", &[])]
    } else if cfg!(target_os = "windows") {
        vec![("clip", &[])]
    } else {
        vec![
            ("wl-copy", &[]),
            ("xclip", &["-selection", "clipboard"]),
            ("xsel", &["--clipboard", "--input"]),
        ]
    }
}

/// Puts text on the clipboard. The text goes in through standard input, never through a shell.
pub fn copy_to_clipboard(text: &str) -> io::Result<()> {
    for (program, arguments) in programs() {
        let mut child = match Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => child,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if let Some(mut input) = child.stdin.take() {
            input.write_all(text.as_bytes())?;
        }
        let status = child.wait()?;
        if status.success() {
            return Ok(());
        }
        return Err(io::Error::other(format!("{program} exited with {status}")));
    }
    Err(io::Error::new(ErrorKind::NotFound, "no clipboard program was found"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_system_has_a_clipboard_program_to_try() {
        assert!(!programs().is_empty());
    }
}
